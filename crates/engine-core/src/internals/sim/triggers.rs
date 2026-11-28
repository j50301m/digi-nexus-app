use super::loop_execution::{ExecutionFact, FactKind};
use super::*;
use crate::internals::loop_references::LoopReferences;
use crate::state::PendingEffect;

#[derive(Clone, Copy)]
enum FieldEffectQuery {
    Responding,
    Held,
}

pub(in crate::internals) struct RunPermit {
    _private: (),
}

pub(super) struct UsedOption {
    _private: (),
}

#[derive(Clone)]
pub(super) enum Activation<'s> {
    UsedOption(&'s UsedOption),
    Pending {
        pending: &'s PendingEffect,
        declared: bool,
        inline: bool,
    },
    Responder {
        source: &'s str,
        index: usize,
        origin: Option<EffectOrigin>,
    },
    OffFieldMain {
        source: &'s str,
        index: usize,
        origin: EffectOrigin,
    },
    Security {
        source: &'s str,
        index: usize,
        timing: When,
    },
    PlayedOption {
        source: &'s str,
    },
}

pub(super) struct EffectRun<'s> {
    source: Option<EffectSource<'s>>,
    outcome: Outcome,
    activation: Option<ReplacementActivation>,
}
impl EffectRun<'_> {
    pub(super) fn activates(&self) -> bool {
        self.outcome.activates()
    }
    pub(super) fn terminal(self) -> ResolvedRun {
        ResolvedRun {
            outcome: self.outcome,
            activation: self.activation,
        }
    }
}
#[cfg(test)]
impl From<Outcome> for EffectRun<'_> {
    fn from(outcome: Outcome) -> Self {
        Self {
            outcome,
            source: None,
            activation: None,
        }
    }
}
struct ReplacementActivation {
    source: CardId,
    index: usize,
    origin: Option<EffectOrigin>,
    iid: Option<Iid>,
    owner: Pid,
    effect: &'static Effect,
    recorded: bool,
}
pub(super) struct ResolvedRun {
    outcome: Outcome,
    activation: Option<ReplacementActivation>,
}
#[derive(Clone, Copy)]
pub(super) enum ReplacementWindow {
    Leave,
    LeaveSet,
    TrashRedirect,
    DeckTrash,
    PlayCost,
    UseCost,
    DigivolveCost,
    LinkCost,
    Digisorption,
}
impl ReplacementWindow {
    fn accepts(self, replacement: &Replace) -> bool {
        matches!(
            (self, replacement),
            (
                Self::Leave | Self::TrashRedirect,
                Replace::PreventLeave | Replace::MoveTo(_)
            ) | (Self::LeaveSet, Replace::PreventLeaves { .. })
                | (Self::DeckTrash, Replace::DeckTrash { .. })
                | (
                    Self::PlayCost,
                    Replace::ReducePlayCost(_) | Replace::PermitDigiXros { .. }
                )
                | (Self::UseCost, Replace::ReduceUseCost(_))
                | (Self::DigivolveCost, Replace::ReduceDigivolveCost(_))
                | (Self::LinkCost, Replace::ReduceLinkCost(_))
                | (Self::Digisorption, Replace::PermitOpponentDigisorption)
        )
    }
}
impl ResolvedRun {
    pub(super) fn costless_replacement(&self, window: ReplacementWindow) -> bool {
        matches!(&self.outcome, Outcome::Prevent(p) if p.cost_sequence.is_empty() && window.accepts(&p.replace))
    }
    pub(super) fn accept(
        self,
        sim: &mut Sim<'_>,
        window: ReplacementWindow,
    ) -> Option<crate::PendingReplacement> {
        if sim.game.result.is_some() {
            return None;
        }
        let Outcome::Prevent(pending) = self.outcome else {
            return None;
        };
        if !window.accepts(&pending.replace) {
            return None;
        }
        let activation = self.activation?;
        sim.loop_execution.record(|| ExecutionFact::build(FactKind::Replacement, |mapper| {
            let mut origin = activation.origin.clone();
            origin.map_loop_references(mapper)?;
            let iid = activation.iid.map(|id| crate::internals::reference::ReferenceMapper::instance(mapper, id)).transpose()?;
            Ok(serde_json::json!({"source": activation.source, "index": activation.index, "origin": origin, "iid": iid, "owner": activation.owner, "replacement": pending.replace.loop_value(mapper)?}))
        }));
        if !activation.recorded && activation.effect.uses_per_turn != 0 {
            sim.bump_use(activation.origin, &activation.source, activation.index);
        }
        match window {
            ReplacementWindow::Leave
            | ReplacementWindow::LeaveSet
            | ReplacementWindow::DeckTrash => {}
            ReplacementWindow::TrashRedirect => sim.push_prevent_activated(
                activation.iid,
                &activation.source,
                activation.owner,
                activation.effect,
            ),
            _ if !activation.recorded
                && (matches!(
                    window,
                    ReplacementWindow::PlayCost
                        | ReplacementWindow::UseCost
                        | ReplacementWindow::DigivolveCost
                        | ReplacementWindow::LinkCost
                        | ReplacementWindow::Digisorption
                ) || !pending.cost_sequence.is_empty()) =>
            {
                sim.push_poll_activated(
                    activation.iid,
                    &activation.source,
                    activation.owner,
                    activation.effect,
                )
            }
            _ => {}
        }
        Some(pending)
    }
    #[cfg(test)]
    pub(super) fn test_outcome(self) -> Outcome {
        self.outcome
    }
}

pub(super) struct ImmediateCandidate {
    pub position: usize,
    pub controller: Pid,
    pub source: CardId,
    pub option: ReactionOption,
}

/// The identity of one effect run — every parameter `Ctx::new` needs besides the board
/// and the answer tape. A run site builds it once, runs step 1 through it ([`Sim::run_at`]), and
/// keeps it so each `Then` continuation is re-run with the SAME identity on the post-op board
/// ([`Sim::resolve_then`]). An ordinary Top box retains its printed card for display throughout
/// the run; inherited, link, granted and invoked boxes retain their actor/donor relation.
pub(crate) struct RunSite {
    pub(super) scope: RunScope,
    pub(super) decision_scope: DecisionScope,
    deferred_completion: bool,
    parent_completion_root: Option<usize>,
    invoked_program: Option<CardId>,
    program: Option<CardId>,
    pause_cause: Option<PauseCause>,
    // Granted and explicitly invoked Top programs display their actor, not this printed card.
    display_actor: bool,
    pub(super) eff: &'static Effect,
    pub(super) self_iid: Option<Iid>,
    /// The asking card for an OFF-FIELD effect (a `[Security]` card, an Option `[Main]`, a
    /// pending's printed card). Ordinary Top effects retain this card across a top change;
    /// actor/donor effects use it as the off-field fallback.
    pub(super) off_field_source: Option<CardId>,
    pub(super) controller: Pid,
    pub(super) event: Event,
    /// N9b: the security-zone responder's own `(owner, index)` (see [`Ctx::security_slot`]).
    pub(super) security_slot: Option<(Pid, usize)>,
    /// M7: the `[Hand][Main]` activating card's hand index (see [`Ctx::activating_hand_idx`]).
    pub(super) activating_hand_idx: Option<usize>,
    deletion_source: Option<ZoneAnchor>,
    source_ref: Option<CardRefId>,
}

#[derive(Clone, Default)]
pub(super) struct RunScope {
    // Recorded by actual execution, shared by the root and its Then/Paid closures.
    read_root: std::cell::Cell<Option<usize>>,
    baseline_sequence: std::cell::Cell<u64>,
    last_answer: std::cell::Cell<Option<usize>>,
}

pub(super) use crate::decision::prompt::catalog::engine_sim_triggers::IMMEDIATE_REACTIONS;

impl RunSite {
    #[cfg(test)]
    pub(super) fn read_root(&self) -> Option<usize> {
        self.scope.read_root.get()
    }

    pub(super) fn new(
        eff: &'static Effect,
        self_iid: Option<Iid>,
        off_field_source: Option<CardId>,
        controller: Pid,
        event: Event,
    ) -> Self {
        RunSite {
            scope: RunScope::default(),
            decision_scope: DecisionScope::default(),
            deferred_completion: false,
            parent_completion_root: None,
            invoked_program: None,
            program: off_field_source.clone(),
            pause_cause: None,
            display_actor: false,
            eff,
            self_iid,
            off_field_source,
            controller,
            event,
            security_slot: None,
            activating_hand_idx: None,
            deletion_source: None,
            source_ref: None,
        }
    }

    pub(super) fn pending(eff: &'static Effect, pe: &PendingEffect, game: &Game) -> Self {
        let mut site = Self::new(
            eff,
            pe.iid,
            Some(pe.source.clone()),
            pe.controller,
            pe.event.clone(),
        );
        site.display_actor = pe.granter.is_some();
        // A pending's anchor is already maintained by zone_exit. Keep it through Paid/Then so
        // an off-field source can locate THIS copy after an earlier step changes its zone.
        site.deletion_source = pe.anchor;
        site.source_ref = pe
            .anchor
            .and_then(ZoneAnchor::slot)
            .and_then(|(zone, index)| zone_exit::card_ref_at(game, zone, index));
        site
    }

    /// Board responders retain their printed source; granted Top boxes retain the actor instead.
    pub(super) fn board_responder(
        eff: &'static Effect,
        iid: Iid,
        printed: CardId,
        actor: Option<CardId>,
        controller: Pid,
        event: Event,
    ) -> Self {
        let display_actor = eff.active_at == ActiveAt::Top && actor.as_ref() != Some(&printed);
        let fallback = if display_actor {
            actor
        } else {
            Some(printed.clone())
        };
        let mut site = Self::new(eff, Some(iid), fallback, controller, event);
        site.display_actor = display_actor;
        site.program = Some(printed);
        site
    }

    pub(super) fn with_program(mut self, card: CardId) -> Self {
        self.program = Some(card);
        self
    }

    pub(super) fn deferred(mut self) -> Self {
        self.deferred_completion = true;
        self
    }

    pub(super) fn at_security(mut self, slot: (Pid, usize), game: &Game) -> Self {
        self.security_slot = Some(slot);
        self.deletion_source = Some(ZoneAnchor::Security {
            owner: slot.0,
            ix: slot.1,
        });
        self.source_ref = zone_exit::card_ref_at(game, ZoneId::Security(slot.0), slot.1);
        self
    }

    pub(super) fn at_trash(mut self, owner: Pid, index: usize, reference: CardRefId) -> Self {
        self.deletion_source = Some(ZoneAnchor::Trash { owner, ix: index });
        self.source_ref = Some(reference);
        self
    }

    pub(super) fn at_hand(mut self, hand_idx: usize, reference: CardRefId) -> Self {
        self.activating_hand_idx = Some(hand_idx);
        self.deletion_source = Some(ZoneAnchor::Hand {
            owner: self.controller,
            ix: hand_idx,
        });
        self.source_ref = Some(reference);
        self
    }
}

/// The most `Then` steps one effect run may chain.
///
/// Repeated processing is authored as a chain, so the bound is not only a runaway-`then` guard:
/// a board can reach it with data alone (one step per face-up security card for BT18-052's
/// per-card ＜De-Digivolve 1＞, one per two Tamers for BT17-075). Exceeding it therefore ABANDONS
/// the action ([`EngineFault::ThenChainTooLong`]) instead of cutting the chain short — a truncated
/// chain does part of an effect and leaves nothing on the board to say which part.
///
/// Set to cover every legal repetition a real board can produce while staying a bound: it is also
/// the ceiling on how much work one replayed action can cost, so it is not raised to "no limit".
/// A genuinely runaway continuation still hits it and still fails loudly.
pub(crate) const MAX_THEN_STEPS: usize = 64;

/// What a `Then` chain did with a §15-7-2 "by X" cost, as the §15-7-5 note has to read it.
///
/// Two facts, not one, because the terminal outcome cannot answer the second. A chain may pay,
/// spend a middle step doing something real, and only THEN run out of things to do — EX5-023
/// ("by trashing 2 cards in your hand, unsuspend this Digimon. Then, if [WereGarurumon] is in its
/// digivolution cards, …") unsuspends and returns `Nothing` when the stack has no such card. The
/// player got the unsuspend; the cost bought exactly what it says. Judging that run by its
/// terminal outcome alone would tell them the opposite.
#[derive(Default)]
pub(super) struct PaidChain {
    /// A `Paid` step's cost went through in full ([`Applied::cost_paid`]).
    paid: bool,
    /// Some step AFTER that cost landed at least one op.
    bought: bool,
    payment_answer: Option<usize>,
    choice_answer: Option<usize>,
    choice_bought: bool,
    payment_notes_start: usize,
    choice_notes_start: usize,
    display: Option<CardId>,
}

impl PaidChain {
    /// Whether the §15-7-5 note is still on the table: a cost was paid and nothing since has
    /// landed. The terminal outcome decides the rest.
    fn bought_nothing_yet(&self) -> bool {
        self.paid && !self.bought
    }
}

/// Q2913–Q2915: a Tamer remains a Tamer unless the evolution effect treats it as a Digimon.
fn retain_digivolution_subject(
    queued: &mut Vec<PendingEffect>,
    registry: &Registry,
    source_is_tamer: bool,
    source_read_as_digimon: bool,
) {
    queued.retain(|pending| {
        registry
            .get(&pending.source)
            .and_then(|card| card.effects.get(pending.effect_idx))
            .is_some_and(|effect| match effect.when.digivolution_subject() {
                Some(DigivolutionSubject::Tamer) => source_is_tamer,
                Some(DigivolutionSubject::Digimon) => source_read_as_digimon,
                Some(DigivolutionSubject::DigimonOrTamer) => true,
                None => false,
            })
    });
}

impl<'a> Sim<'a> {
    /// Resolve one pending effect: run it (replay-aware), apply its ops. §15-14-1: a
    /// `[Once Per Turn]` effect already used this turn is skipped; one that activates
    /// (produces ops) records its use.
    pub(super) fn run_effect(&mut self, pe: &PendingEffect) -> Result<(), NeedDecision> {
        self.run_effect_inner(
            pe,
            None,
            false,
            RunScope::default(),
            DecisionScope::default(),
            None,
            None,
        )
        .map(|_| ())
    }

    /// [`Sim::run_effect`] for an effect the player DECLARED by picking it — the `[Counter]`
    /// window (ruling 87). The pick is the activation answer, so the run takes `Some(true)` and
    /// never asks a second time; and a declared run that produces no op at all still counts as
    /// an activation (§15-14-1-4): it is logged, its processing condition is recorded unmet, and
    /// its per-turn use is spent.
    pub(super) fn run_effect_declared(&mut self, pe: &PendingEffect) -> Result<(), NeedDecision> {
        self.run_effect_inner(
            pe,
            Some(true),
            true,
            RunScope::default(),
            DecisionScope::default(),
            None,
            None,
        )
        .map(|_| ())
    }

    /// Resolve an actually dequeued pending with its batch authority. A row click supplies
    /// one activation YES; declining optional processing is separate replay-local authority.
    pub(super) fn run_effect_gated(
        &mut self,
        pe: &PendingEffect,
        gate_preanswer: Option<bool>,
    ) -> Result<(), NeedDecision> {
        self.run_effect_inner(
            pe,
            gate_preanswer,
            false,
            RunScope::default(),
            DecisionScope::pending(pe.controller, pe.sequence),
            None,
            None,
        )
        .map(|_| ())
    }

    /// The same pending authority, source and OPT path, with the checked card's
    /// local fate available to its owner's marker. No checked card is stored in Game.
    pub(super) fn run_checked_effect_gated(
        &mut self,
        pe: &PendingEffect,
        gate: Option<bool>,
        checked: &mut security::CheckedSecurity<'_>,
    ) -> Result<(), NeedDecision> {
        if matches!(checked.resolve, SecResolve::ConsumedNow) {
            return Ok(());
        }
        self.run_effect_inner(
            pe,
            gate,
            false,
            RunScope::default(),
            DecisionScope::pending(pe.controller, pe.sequence),
            None,
            Some(checked),
        )
        .map(|_| ())
    }

    /// Resolve an explicitly invoked box before returning to its parent's next op.
    /// Keep a separate child run/source, but leave completion of the enclosing effect
    /// to the caller: neither ordinary pending nor a probe may settle between them.
    pub(super) fn run_effect_inline(
        &mut self,
        pe: &PendingEffect,
        invocation: EffectInvocation,
        invoking_source: Option<EffectSource<'_>>,
    ) -> Result<bool, NeedDecision> {
        if let Some(iid) = pe.iid {
            let restricted = self.read_query(|reader| {
                reader.invocation_timing_blocked(iid, pe.event.matches())
                    || reader.granted_box_is_dormant(
                        iid,
                        &pe.source,
                        pe.effect_idx,
                        pe.granter,
                        pe.origin.as_ref(),
                        pe.granted_source,
                    )
            })?;
            if restricted {
                return Ok(false);
            }
        }
        self.run_effect_inner(
            pe,
            None,
            false,
            RunScope::default(),
            DecisionScope::default(),
            Some((invocation, invoking_source)),
            None,
        )
    }

    /// The common body for pending, declared and inline invocations. `declared`: the run was declared by
    /// the player's pick (see [`Sim::run_effect_declared`]).
    // Invocation, decision and checked-security scopes have independent lifetimes.
    #[allow(clippy::too_many_arguments)]
    fn run_effect_inner(
        &mut self,
        pe: &PendingEffect,
        gate_preanswer: Option<bool>,
        declared: bool,
        scope: RunScope,
        decision_scope: DecisionScope,
        inline: Option<(EffectInvocation, Option<EffectSource<'_>>)>,
        mut checked: Option<&mut security::CheckedSecurity<'_>>,
    ) -> Result<bool, NeedDecision> {
        // (§15-4-4 / Q6819): a pending whose card left the zone it occupied at
        // enqueue time can no longer activate. Checked here as well as in the prune so a
        // pending killed MID-BATCH (resolving one pending moved another's card — the Q6815
        // ＜Ascension＞ shape) dies even before the next prune sweep.
        if pe.anchor == Some(ZoneAnchor::Departed) {
            return Ok(false);
        }
        // Round 2: a §16 keyword pending has no `effects` box — its engine-fixed
        // body acts on the anchored slot. ＜Fortitude＞ is MANDATORY (§16-27) and takes no
        // gate; ＜Ascension＞'s "you may" IS its gate, so the picker/skip-all pre-answer
        // threads through (§16-43).
        if pe.kind != PendingKind::Effect {
            let gate_preanswer = if pe.kind.clone().keyword_copy().is_some()
                && self.decisions.covers(decision_scope, pe.controller)
            {
                Some(false)
            } else {
                gate_preanswer
            };
            self.begin_run(&scope);
            let result = match pe.kind {
                PendingKind::Fortitude => self.fortitude_replay(pe),
                PendingKind::Ascension => {
                    self.ascension_reaction(pe, gate_preanswer, decision_scope)
                }
                PendingKind::Piercing { attack_id } => self.activate_piercing(pe, attack_id),
                PendingKind::Alliance { .. } | PendingKind::Raid { .. } => {
                    self.attack_keyword(pe, gate_preanswer)
                }
                PendingKind::Retaliation { target } => self.retaliation_reaction(pe, target),
                PendingKind::Vortex { .. }
                | PendingKind::Overclock { .. }
                | PendingKind::Execute { .. }
                | PendingKind::Engage { .. } => self.end_turn_keyword(pe, gate_preanswer),
                PendingKind::Processing => self.run_pending_processing(pe, gate_preanswer),
                PendingKind::Effect => Ok(()),
            };
            self.record_asking_scope(&scope, &result);
            result?;
            return self.complete_run(&scope).map(|_| true);
        }
        let Some(eff) = self.resolve(&pe.source, pe.effect_idx) else {
            return Ok(false);
        };
        if self.at_cap(&pe.source, pe.effect_idx, eff, pe.origin.clone()) {
            return Ok(false);
        }
        // §15-4-4: the pending source must still have an active effect.
        if !self.read_query(|reader| reader.pending_still_owned(pe, eff))? {
            return Ok(false);
        }
        let mut site = RunSite::pending(eff, pe, self.game);
        site.display_actor |= inline.is_some();
        site.scope = scope;
        site.decision_scope = decision_scope;
        site.deferred_completion = inline.is_some();
        site.parent_completion_root = inline.and(self.applying_completion_root);
        site.invoked_program = inline.map(|_| pe.source.clone());
        // A held/absorbed Top box acts from its carrier, even after a cost removes
        // that carrier. Keep the printed program separately for OPT and donor display.
        if inline.is_some() && eff.active_at == ActiveAt::Top {
            site.off_field_source = self.run_display_source(&site, true);
        }
        if let Some((contract, Some(source))) = inline
            && contract.as_this_effect.is_some()
        {
            // The program remains the referenced box; the acting card supplies the
            // source and its fallback after leaving during a By cost (§15-15-7-3).
            site.off_field_source = Some(source.card.to_owned());
        }
        self.begin_run(&site.scope);
        // A provably-dead run never asks its activation gate: when even a YES could do
        // nothing (viability probe), pre-answer NO so it resolves silently — identical
        // outcome (§15-1 "activates, no ops"), one less pointless popup. This covers every
        // card that asks its gate BEFORE collecting candidates, without per-card reorders.
        // Only an unanswered gate is substituted; a picker-derived Some(_) stays authoritative.
        let gate_preanswer = if gate_preanswer.is_none() && inline.is_none() {
            let selected = self
                .probe
                .as_ref()
                .is_some_and(|p| p.asking_read_scope.map(|s| s.0) == site.scope.read_root.get());
            let reads = self.live_reads(None, selected);
            let verdict = EffectProbe::decision(self, pe.controller, reads.as_ref()).pending(pe);
            self.finish_live_reads(reads.as_ref())?;
            if verdict.is_proven_dead() {
                Some(false)
            } else {
                None
            }
        } else {
            gate_preanswer
        };
        // An OFF-FIELD pending effect (no `iid` — a `{Hand}[Counter]` ＜Blast Digivolve＞,
        // an end-of-turn under-card responder, …) has no acting instance to take a display source
        // from, so name the card itself as the off-field source. Its decision prompt then shows the
        // card the effect is printed on (e.g. ＜Blast Digivolve＞'s "into THIS card"), instead of a
        // sourceless prompt. Ordinary Top boxes retain that printed card across top changes;
        // actor/donor relations use the shared display derivation and its off-field fallback.
        // Same-controller granted picks still carry the donor as their cause.
        let src = EffectSource::pending(pe, eff, self.board(self.game.turn), self.registry)
            .with_decision_scope(decision_scope);
        let (actor, prior_facts) = match pe.event.single_deletion() {
            Some(Deletion { iid, facts, .. })
                if pe.iid.is_none() && eff.when == When::OnDeletion =>
            {
                (Some(*iid), facts.as_ref())
            }
            _ => (pe.iid, None),
        };
        let actor_facts = actor
            .map(|iid| self.capture_card_at_event(iid))
            .transpose()?
            .flatten()
            .or_else(|| prior_facts.cloned());
        let src = src.acting_as(actor, actor_facts.as_ref());
        let mut src = match inline {
            Some((contract, Some(invoker))) if contract.as_this_effect.is_some() => invoker
                .on_instance(pe.iid)
                .with_decision_scope(decision_scope),
            Some(_) if eff.active_at == ActiveAt::Top => EffectSource::effect(
                site.off_field_source.as_deref().unwrap_or(&pe.source),
                BoxIdx::Effect(pe.effect_idx),
            )
            .on_instance(pe.iid)
            .resolving(eff.when, eff.active_at)
            .with_decision_scope(decision_scope),
            _ => src,
        }
        .acting_as(actor, actor_facts.as_ref())
        .with_source_fallback(self.board(self.game.turn), self.registry);
        if inline.is_some() && eff.active_at == ActiveAt::Top {
            // Timing belongs to the invoked box even when actor and donor print
            // the same card number. Donor visibility is a separate display decision.
            src.when = Some(EffectTiming::trigger_when(eff.when, &pe.event));
            if self.run_display_source(&site, true).as_deref() != Some(pe.source.as_str()) {
                src.invoked_from = Some(&pe.source);
            }
        }
        src.program = Some((&pe.source, BoxIdx::Effect(pe.effect_idx)));
        site.pause_cause = Some(PauseCause::new(src, pe.controller, self.registry));
        let (outcome, activated) = self.run_activated_at(
            &site,
            gate_preanswer,
            Activation::Pending {
                pending: pe,
                declared,
                inline: inline.is_some(),
            },
            src,
        )?;
        self.resolve_and_apply(outcome, &site, |sim, ops| {
            if let Some(checked) = checked.as_deref_mut() {
                sim.apply_checked_reactor_ops(ops, src, pe, checked)
            } else {
                sim.apply_sequence(ops, Some(src), pe.controller, pe.generation)
            }
        })?;
        Ok(activated)
    }

    /// The chain-spine line for a pending effect that is resolving, named the way the decision
    /// prompt names it.
    fn push_pending_activated(&mut self, pe: &PendingEffect, eff: &'static Effect, inline: bool) {
        let (source, mut inherited_from) = self.pending_actor(pe, eff);
        let invoked_from = if inline && eff.active_at == ActiveAt::Top {
            inherited_from.take()
        } else {
            None
        };
        self.push_effect_activated(
            source,
            pe.controller,
            EffectTiming::trigger_when(eff.when, &pe.event),
            inherited_from,
            pe.granter.is_some() || eff.active_at == ActiveAt::Granted,
            eff.active_at == ActiveAt::Link,
            invoked_from,
            self.registry
                .get(&pe.source)
                .and_then(|card| card.effect_ref(pe.effect_idx)),
        );
    }

    /// Use the departed face for self-deletion; retain the source box even for equal card numbers.
    fn pending_actor(
        &self,
        pe: &PendingEffect,
        eff: &'static Effect,
    ) -> (CardRef, Option<CardRef>) {
        let own_deletion = eff.when == When::OnDeletion && eff.active_at.live_in_battle_area();
        let top = match pe.iid {
            Some(iid) => self.top_face(iid),
            None => match pe.event.single_deletion() {
                Some(Deletion { top, .. }) if own_deletion && !top.is_empty() => Some(top.clone()),
                _ => None,
            },
        };
        // Only attribute to a known top face. If the instance's top can't be read (gone / empty
        // stack), fall back to naming the source card itself — never a nameless actor.
        // `top.is_some()` also covers off-field effects (pe.iid == None).
        let inherited = top.is_some()
            && (matches!(
                eff.active_at,
                ActiveAt::Inherited | ActiveAt::Breeding | ActiveAt::Link | ActiveAt::Granted
            ) || pe.granter.is_some()
                || top.as_deref() != Some(pe.source.as_str()));
        let source = if inherited {
            CardRef {
                iid: pe.iid,
                card: top,
            }
        } else {
            CardRef {
                iid: pe.iid,
                card: Some(pe.source.clone()),
            }
        };
        let inherited_from = inherited.then(|| CardRef::named(pe.source.clone()));
        (source, inherited_from)
    }

    /// ST13-14: apply an effect's ops, threading the effect's `source` card explicitly to the op
    /// handlers (no ambient state) so the targeted-op immunity check can tell "the cause is this
    /// effect" (`Immunity::OpponentDigimonEffects`). Nested resolutions (a `Delete` op polling a
    /// `WouldBeDeleted` prevention that itself resolves an effect) get their OWN `source` down their
    /// own call chain, with this batch's `source` untouched — so there is no stale-source hazard
    /// and nothing to restore. The convenience wrapper for "these ops belong to `source`".
    pub(super) fn apply_effect_ops(
        &mut self,
        ops: Vec<Op>,
        source: &str,
        box_idx: BoxIdx,
        actor: Option<Iid>,
        controller: Pid,
        generation: u32,
    ) -> Result<Applied, NeedDecision> {
        let facts = actor
            .map(|iid| self.capture_card_at_event(iid))
            .transpose()?
            .flatten();
        self.apply_sequence(
            ops,
            Some(EffectSource::effect(source, box_idx).acting_as(actor, facts.as_ref())),
            controller,
            generation,
        )
    }

    /// D7 (Q6496/Q6497/Q6498): apply ops produced by a DUAL card's **Option side** —
    /// a §9-1 use ([`Sim::use_option_card`]) or a BT25-104 direct activation
    /// ([`crate::Op::ActivateOptionSideMain`]). Identical to [`Sim::apply_effect_ops`] except the
    /// source is typed as an OPTION-card effect for the §15-1-3 immunities, whatever the card's
    /// printed `card_type` (a DUAL card prints `Digimon`; Q6498 rules its Option-side [Main]
    /// an Option effect). A plain Option card routed here types identically to before.
    pub(super) fn apply_option_side_ops(
        &mut self,
        ops: Vec<Op>,
        source: &str,
        box_idx: BoxIdx,
        controller: Pid,
        generation: u32,
    ) -> Result<Applied, NeedDecision> {
        self.apply_sequence(
            ops,
            Some(EffectSource::option_side(source, box_idx)),
            controller,
            generation,
        )
    }

    fn bump_use(&mut self, origin: Option<EffectOrigin>, source: &str, idx: usize) {
        let Some(origin) = origin else {
            self.fault.set(Some(EngineFault::MissingEffectOrigin));
            return;
        };
        let count = self
            .game
            .used_counts
            .entry((origin, source.to_owned(), idx))
            .or_default();
        *count = count.saturating_add(1);
    }

    pub(super) fn begin_option_activation(
        &mut self,
        source: &str,
        controller: Pid,
        effects: &'static [Effect],
    ) -> UsedOption {
        self.push_effect_activated(
            CardRef::named(source.to_owned()),
            controller,
            When::Main,
            None,
            false,
            false,
            None,
            effects
                .iter()
                .find(|effect| effect.is_use_main())
                .and_then(|effect| {
                    self.registry
                        .get(source)
                        .and_then(|card| card.effect_ref_for(effect))
                }),
        );
        UsedOption { _private: () }
    }

    /// Running the initial body also owns its activation line and per-turn use.
    pub(super) fn run_activated_at<'s>(
        &mut self,
        site: &RunSite,
        gate: Option<bool>,
        activation: Activation<'_>,
        source: EffectSource<'s>,
    ) -> Result<(EffectRun<'s>, bool), NeedDecision> {
        if !crate::state::turn_scope_active(self.game.turn, site.controller, site.eff.turn) {
            return Ok((
                EffectRun {
                    source: None,
                    outcome: Outcome::Nothing,
                    activation: None,
                },
                false,
            ));
        }
        let source = Some(
            source
                .with_registered_box(self.registry)
                .with_source_fallback(self.board(self.game.turn), self.registry),
        );
        let outcome = self.run_at_inner(site, gate, source)?;
        let declared = matches!(&activation, Activation::Pending { declared: true, .. });
        let activated =
            outcome.activates() || declared || matches!(activation, Activation::UsedOption(_));
        self.loop_execution.record(|| ExecutionFact::build(FactKind::Program, |mapper| {
            let mut event = site.event.clone();
            event.map_loop_references(mapper)?;
            let origin = match &activation {
                Activation::Pending { pending, .. } => pending.origin.as_ref(),
                Activation::Responder { origin, .. } => origin.as_ref(),
                Activation::OffFieldMain { origin, .. } => Some(origin),
                Activation::Security { .. } | Activation::PlayedOption { .. } | Activation::UsedOption(_) => None,
            };
            let mut source_ref = site.source_ref.or(match origin {
                Some(EffectOrigin::Card(reference)) => Some(*reference),
                _ => None,
            });
            if source_ref.is_none() && (site.deletion_source.is_some_and(|anchor| !matches!(anchor, ZoneAnchor::Departed)) || site.activating_hand_idx.is_some() || site.security_slot.is_some()) {
                return Err(crate::internals::loop_references::Uncertified);
            }
            source_ref.map_loop_references(mapper)?;
            let mut anchor = site.deletion_source.map(ZoneAnchor::without_position);
            anchor.map_loop_references(mapper)?;
            let activation = match &activation {
                Activation::Pending { pending, .. } => {
                    let mut pending = (**pending).clone();
                    pending.sequence = 0;
                    pending.generation = 0;
                    pending.prior_position = None;
                    pending.anchor = pending.anchor.map(ZoneAnchor::without_position);
                    pending.map_loop_references(mapper)?;
                    serde_json::json!(["Pending", pending])
                }
                Activation::Responder { source, index, origin } => {
                    let mut origin = origin.clone();
                    origin.map_loop_references(mapper)?;
                    serde_json::json!(["Responder", source, index, origin])
                }
                Activation::OffFieldMain { source, index, origin } => {
                    let mut origin = origin.clone();
                    origin.map_loop_references(mapper)?;
                    serde_json::json!(["OffFieldMain", source, index, origin])
                }
                Activation::Security { source, index, timing } => serde_json::json!(["Security", source, index, timing]),
                Activation::PlayedOption { source } => serde_json::json!(["PlayedOption", source]),
                Activation::UsedOption(_) => serde_json::json!(["UsedOption"]),
            };
            Ok(serde_json::json!({"activation": activation, "source": source.map(|source| source.loop_value(mapper)).transpose()?, "event": event, "source_ref": source_ref, "anchor": anchor, "controller": site.controller, "security_slot": site.security_slot.map(|(owner, _)| (owner, 0usize)), "hand": site.activating_hand_idx.map(|_| 0usize), "activated": activated}))
        }));

        if let Activation::UsedOption(receipt) = &activation {
            let _ = receipt;
            return Ok((
                EffectRun {
                    source,
                    outcome,
                    activation: None,
                },
                true,
            ));
        }

        if activated {
            let spend = match &activation {
                Activation::Pending { pending, .. } => Some((
                    pending.origin.clone(),
                    pending.source.as_str(),
                    pending.effect_idx,
                )),
                Activation::Responder {
                    source,
                    index,
                    origin,
                } => Some((origin.clone(), *source, *index)),
                Activation::OffFieldMain {
                    source,
                    index,
                    origin,
                } => Some((Some(origin.clone()), *source, *index)),
                Activation::Security { .. }
                | Activation::PlayedOption { .. }
                | Activation::UsedOption(_) => None,
            };
            if site.eff.uses_per_turn != 0
                && let Some((origin, source, index)) = spend
            {
                self.bump_use(origin, source, index);
            }
            match activation {
                Activation::UsedOption(_) => {}
                Activation::Pending {
                    pending, inline, ..
                } => self.push_pending_activated(pending, site.eff, inline),
                Activation::Responder { source, .. } => {
                    self.push_poll_activated(site.self_iid, source, site.controller, site.eff)
                }
                Activation::PlayedOption { source } => {
                    self.push_poll_activated(None, source, site.controller, site.eff)
                }
                Activation::OffFieldMain { source, index, .. } => self.push_effect_activated(
                    CardRef::named(source.to_owned()),
                    site.controller,
                    site.eff.when,
                    None,
                    false,
                    false,
                    None,
                    self.registry
                        .get(source)
                        .and_then(|card| card.effect_ref(index)),
                ),
                Activation::Security {
                    source,
                    index,
                    timing,
                } => self.push_effect_activated(
                    CardRef::named(source.to_owned()),
                    site.controller,
                    timing,
                    None,
                    false,
                    false,
                    None,
                    self.registry
                        .get(source)
                        .and_then(|card| card.effect_ref(index)),
                ),
            }
        }
        let replacement = match activation {
            Activation::Responder {
                source,
                index,
                origin,
            } => Some(ReplacementActivation {
                source: source.to_owned(),
                index,
                origin,
                iid: site.self_iid,
                owner: site.controller,
                effect: site.eff,
                recorded: activated,
            }),
            _ => None,
        };
        Ok((
            EffectRun {
                source,
                outcome,
                activation: replacement,
            },
            activated,
        ))
    }

    /// Run `site`'s effect (step 1) with no picker pre-answer. The site is kept by
    /// the caller so a `Then` continuation can be re-run with the same identity
    /// ([`Self::resolve_body`]).
    #[cfg(test)]
    pub(super) fn run_at(&mut self, site: &RunSite) -> Result<Outcome, NeedDecision> {
        self.run_at_inner(site, None, None)
    }

    /// §15-7-5: the "by X" content was executed in full and the processing after it did nothing.
    /// Display-only note and log entry. Capture the source before a cost can move it;
    /// attribution uses the execution root and the answer that authorized the payment.
    fn note_paid_for_nothing(
        &mut self,
        site: &RunSite,
        display: Option<CardId>,
        answer: Option<usize>,
        notes_start: usize,
    ) {
        // Same card the note is filed under, so the log line and the gate's warning name the
        // same face — not `site_actor`, which reads the POST-cost top.
        self.say_paid_for_nothing(
            CardRef {
                iid: site.self_iid,
                card: display.clone(),
            },
            site.controller,
        );
        self.note_run(site, display, NoteKind::PaidForNothing, answer, notes_start);
    }

    fn note_run(
        &mut self,
        site: &RunSite,
        display: Option<CardId>,
        kind: NoteKind,
        answer: Option<usize>,
        notes_start: usize,
    ) {
        if kind == NoteKind::ChoiceDidNothing
            && !(self.probe.is_some()
                && answer.is_some_and(|i| {
                    self.answers.get(i).is_some_and(|answer| match answer {
                        Answer::Indices(_) => true,
                        Answer::Optional(Some(selected)) => {
                            matches!(**selected, Answer::Indices(_))
                        }
                        _ => false,
                    })
                }))
        {
            return;
        }
        let mut note = ResolutionNote::new(site.self_iid, display, kind);
        note.origin = site.scope.read_root.get().map(|root| (root, answer));
        let mut blocks = self
            .notes
            .iter()
            .skip(notes_start)
            .filter(|note| {
                note.kind == NoteKind::ProcessingBlocked
                    && note
                        .origin
                        .is_some_and(|(root, _)| Some(root) == site.scope.read_root.get())
            })
            .filter_map(|note| note.blocked.as_ref());
        let first = blocks.next();
        note.blocked = first
            .filter(|first| blocks.all(|other| other == *first))
            .cloned();
        self.notes.push(note);
    }

    pub(super) fn note_blocked_processing(&mut self, blocked: BlockedProcessing) {
        if self.probe.is_none() {
            return;
        }
        let Some(root) = self.applying_read_root else {
            return;
        };
        let mut note = ResolutionNote::new(None, None, NoteKind::ProcessingBlocked);
        note.origin = Some((root, None));
        note.blocked = Some(blocked);
        self.notes.push(note);
    }

    /// Called only after a replacement cost succeeded and its entire benefit was denied.
    pub(super) fn note_suppressed_replacement(
        &mut self,
        site: &RunSite,
        mut chain: PaidChain,
        had_cost: bool,
        blocked: Option<BlockedProcessing>,
    ) {
        if had_cost && (!chain.paid || chain.payment_answer != site.scope.last_answer.get()) {
            chain.paid = true;
            chain.bought = false;
            chain.payment_answer = site.scope.last_answer.get();
            chain.payment_notes_start = self.notes.len();
        }
        if chain.bought_nothing_yet() {
            if let Some(blocked) = blocked {
                self.note_blocked_processing(blocked);
            }
            self.note_paid_for_nothing(
                site,
                chain.display,
                chain.payment_answer,
                chain.payment_notes_start,
            );
        }
    }

    /// Whether an applied batch accomplished anything at all. Read per op rather than through
    /// [`Applied::cost_paid`]: a PARTIAL count did something, and `cost_paid` calls it unpaid.
    fn applied_nothing(applied: &Applied) -> bool {
        applied.reports().iter().all(|r| r.count() == 0)
    }

    /// Process the chain before its terminal body, also reporting what the chain did with its §15-7-2 cost —
    /// the caller that applies the terminal ops needs that to judge the terminal batch.
    fn resolve_then_tracked(
        &mut self,
        mut outcome: Outcome,
        site: &RunSite,
        source: Option<EffectSource<'_>>,
        mut apply: impl FnMut(&mut Self, Vec<Op>) -> Result<Applied, NeedDecision>,
    ) -> Result<(Outcome, PaidChain), NeedDecision> {
        let mut steps = 0usize;
        let mut chain = PaidChain {
            choice_answer: site.scope.last_answer.get(),
            choice_notes_start: self.notes.len(),
            payment_notes_start: self.notes.len(),
            display: self.run_display_source(site, false),
            ..PaidChain::default()
        };
        loop {
            if self.game.result.is_some() {
                return Ok((Outcome::Nothing, chain));
            }
            let (ops, then, payment) = match outcome {
                Outcome::ThenSequence { ops, then } => (ops, then, None),
                Outcome::PaidSequence(crate::PaidContinuation {
                    cost,
                    then,
                    failure,
                    requirements,
                }) => (cost, then, Some((failure, requirements))),
                terminal => return Ok((terminal, chain)),
            };
            let gated = payment.is_some();
            steps += 1;
            if steps > MAX_THEN_STEPS {
                self.record_then_overflow(site);
                // An engine fault bought nothing: hand back a cleared chain, not "paid for nothing".
                return Ok((Outcome::Nothing, PaidChain::default()));
            }
            // The two empty-batch rules, side by side (see `Outcome::ThenSequence` / `Outcome::PaidSequence`):
            // a `Then` with an empty step 1 is just its step 2 — an authoring error, loud in
            // test builds, run on in production; a `Paid` with an EMPTY cost is a cost that could
            // not be assembled (no candidate to pay with), which §15-7-2 reads as "the by X
            // content was not executed" — nothing after it happens, and the log says so.
            // `Applied::cost_paid` answers `true` for an empty batch, so the empty case is
            // decided here, before any report exists.
            if gated && ops.is_empty() {
                let actor = self.site_actor(site);
                self.say_processing_condition_unmet(actor, site.controller);
                return Ok((Outcome::Nothing, chain));
            }
            #[cfg(test)]
            assert!(
                gated || !ops.is_empty(),
                "Outcome::ThenSequence with an empty step: return the continuation's outcome directly"
            );
            let applied = self.apply_in_run(site, |sim| apply(sim, ops))?;
            if self.game.result.is_some() {
                return Ok((Outcome::Nothing, chain));
            }
            // §15-7-2: a "by X" cost that was not executed in full buys nothing — the effect
            // ends here, and the log says why the rest never happened.
            let paid = payment
                .as_ref()
                .is_some_and(|(_, requirements)| requirements.met(&applied));
            if gated && !paid {
                let actor = self.site_actor(site);
                self.say_processing_condition_unmet(actor, site.controller);
                if matches!(payment, Some((crate::card_def::PaymentFailure::Stop, _))) {
                    return Ok((Outcome::Nothing, chain));
                }
            }
            // A MIDDLE step that landed after the cost is what the chain bought — read here, on
            // the step's own report, because the terminal outcome cannot see it. Ordered before
            // the `paid` update so a cost batch never counts as its own benefit.
            if chain.paid && !gated && !Self::applied_nothing(&applied) {
                chain.bought = true;
            }
            chain.choice_bought |= !Self::applied_nothing(&applied);
            if paid && (!chain.paid || chain.payment_answer != site.scope.last_answer.get()) {
                chain.paid = true;
                chain.bought = false;
                chain.payment_answer = site.scope.last_answer.get();
                chain.payment_notes_start = self.notes.len();
            }
            outcome = self.run_then(site, then, &applied, source)?;
            if chain.choice_answer != site.scope.last_answer.get() {
                chain.choice_answer = site.scope.last_answer.get();
                chain.choice_bought = false;
                chain.choice_notes_start = self.notes.len();
            }
        }
    }

    /// The card a run site's own log lines name: the acting instance's current face, or the
    /// off-field card the run is printed on.
    fn site_actor(&self, site: &RunSite) -> CardRef {
        match site.self_iid {
            Some(iid) => CardRef {
                iid: Some(iid),
                card: self.top_face(iid).or_else(|| site.off_field_source.clone()),
            },
            None => CardRef {
                iid: None,
                card: site.off_field_source.clone(),
            },
        }
    }

    /// Name the run that ran out of `Then` steps and record the fault. First writer wins: the
    /// chain that overflowed FIRST is the one to look at, and the run keeps unwinding through
    /// sites that cannot know a fault is outstanding.
    fn record_then_overflow(&mut self, site: &RunSite) {
        if self.fault.get().is_some() {
            return;
        }
        self.fault.set(Some(EngineFault::ThenChainTooLong {
            box_id: self.printed_box(site),
            limit: MAX_THEN_STEPS,
        }));
    }

    /// Which printed box `site.eff` is, if any. The acting instance's WHOLE stack is searched, not
    /// just its top card: an inherited box is printed on a digivolution card, and its running
    /// effect is not in the top card's `effects` at all — reading the top face there named the
    /// wrong card AND lost the index. Link cards and the off-field source (a `[Security]` card, an
    /// Option `[Main]`) are searched for the same reason. `None` for a run whose effect is printed
    /// on no card in reach: a granted body, an engine-driven site.
    fn printed_box(&self, site: &RunSite) -> Option<EffectBoxId> {
        let mut cards: Vec<CardId> = Vec::new();
        if let Some(inst) = site
            .self_iid
            .and_then(|iid| self.find_field_instance(iid))
            .and_then(|(p, zone, ix)| {
                let side = self.game.players.get(p)?;
                match zone {
                    FieldZone::Battle => side.battle.get(ix),
                    FieldZone::Breeding => side.breeding.get(ix),
                }
            })
        {
            cards.extend(inst.all_ids().cloned());
            cards.extend(inst.links.iter().map(CardInstance::number).cloned());
        }
        cards.extend(site.invoked_program.clone());
        cards.extend(site.off_field_source.clone());
        cards.into_iter().find_map(|c| {
            let def = self.registry.get(&c)?;
            let index = def.effects.iter().position(|e| std::ptr::eq(e, site.eff))?;
            Some(EffectBoxId {
                card: def.number,
                index,
                active_at: def.effects.get(index)?.active_at,
            })
        })
    }

    /// The `Then` chain plus applying the terminal `Ops` through the SAME `apply` — the
    /// tail every non-poll run site shares. A terminal `Prevent` is dropped here (only a poll site
    /// honours a replacement); `Nothing` is nothing.
    ///
    /// It drives the chain itself rather than going through [`Self::resolve_body`] because the
    /// §15-7-5 note needs the terminal batch's REPORT, which only exists on this side of the
    /// apply.
    pub(super) fn resolve_and_apply<'s>(
        &mut self,
        outcome: impl Into<EffectRun<'s>>,
        site: &RunSite,
        mut apply: impl FnMut(&mut Self, Vec<Op>) -> Result<Applied, NeedDecision>,
    ) -> Result<(), NeedDecision> {
        let result = self.resolve_body(outcome, site, &mut apply).map(|_| ());
        if site.deferred_completion {
            self.record_asking_scope(&site.scope, &result);
            result?;
            // An invoked child ends inside its parent's processing. Warning evaluation
            // stops here too, without the ordinary complete_run's pending/rule drain.
            if site.invoked_program.is_some()
                && self.probe_completes_site(site)
                && let Some(probe) = &self.probe
            {
                return Err(probe.pause(&PROBE_EFFECT));
            }
            self.finish_public_security_holds(site.scope.read_root.get());
            Ok(())
        } else {
            self.finish_site(site, result)
        }
    }

    pub(super) fn finish_site<T>(
        &mut self,
        site: &RunSite,
        result: Result<T, NeedDecision>,
    ) -> Result<T, NeedDecision> {
        // §15-8-3-2: an immediate responder ends inside its enclosing rule/effect processing.
        if result.is_ok()
            && site.eff.when.category() == Category::Immediate
            && self.probe_completes_site(site)
            && let Some(probe) = &self.probe
        {
            return Err(probe.pause(&PROBE_EFFECT));
        }
        self.finish_scope(&site.scope, result)
    }

    pub(super) fn finish_scope<T>(
        &mut self,
        scope: &RunScope,
        result: Result<T, NeedDecision>,
    ) -> Result<T, NeedDecision> {
        let result = result.and_then(|value| {
            if self.game.result.is_none() {
                self.finish_effect_attacks(scope.read_root.get())?;
                self.complete_run(scope)?;
            }
            self.finish_public_security_holds(scope.read_root.get());
            Ok(value)
        });
        self.record_asking_scope(scope, &result);
        result
    }

    pub(super) fn probe_completes_site(&self, site: &RunSite) -> bool {
        self.probe.as_ref().is_some_and(|p| {
            p.effect_stop
                && p.after_answer(self.used)
                && p.asking_read_scope.map(|s| s.0) == site.scope.read_root.get()
        })
    }

    fn record_asking_scope<T>(&mut self, scope: &RunScope, result: &Result<T, NeedDecision>) {
        // An inner question wins; unwinding must not claim it for its parent.
        if result.is_err() && self.asking_read_scope.is_none() {
            self.asking_read_scope = scope
                .read_root
                .get()
                .map(|root| (root, self.read_invocations));
        }
    }

    pub(super) fn resolve_body<'s>(
        &mut self,
        outcome: impl Into<EffectRun<'s>>,
        site: &RunSite,
        mut apply: impl FnMut(&mut Self, Vec<Op>) -> Result<Applied, NeedDecision>,
    ) -> Result<(ResolvedRun, PaidChain), NeedDecision> {
        let EffectRun {
            source,
            outcome,
            activation,
        } = outcome.into();
        // Capture the source before paying a cost that may remove it.
        let display = self.run_display_source(site, false);
        let (terminal, chain) = self.resolve_then_tracked(outcome, site, source, &mut apply)?;
        if self.game.result.is_some() {
            return Ok((
                ResolvedRun {
                    outcome: Outcome::Nothing,
                    activation,
                },
                chain,
            ));
        }
        match terminal {
            Outcome::Sequence(ops) => {
                let applied = self.apply_in_run(site, |sim| apply(sim, ops))?;
                // §15-7-5: the cost went through and nothing after it landed — an empty batch, or
                // ops whose targets were all immune or all gone by the time the batch ran.
                if self.game.result.is_none() && Self::applied_nothing(&applied) {
                    if chain.bought_nothing_yet() {
                        self.note_paid_for_nothing(
                            site,
                            display.clone(),
                            chain.payment_answer,
                            chain.payment_notes_start,
                        );
                    }
                    if !chain.choice_bought && chain.choice_answer.is_some() {
                        self.note_run(
                            site,
                            display,
                            NoteKind::ChoiceDidNothing,
                            chain.choice_answer,
                            chain.choice_notes_start,
                        );
                    }
                }
            }
            Outcome::Nothing => {
                if chain.bought_nothing_yet() {
                    self.note_paid_for_nothing(
                        site,
                        display.clone(),
                        chain.payment_answer,
                        chain.payment_notes_start,
                    );
                }
                if !chain.choice_bought && chain.choice_answer.is_some() {
                    self.note_run(
                        site,
                        display,
                        NoteKind::ChoiceDidNothing,
                        chain.choice_answer,
                        chain.choice_notes_start,
                    );
                }
            }
            terminal => {
                return Ok((
                    ResolvedRun {
                        outcome: terminal,
                        activation,
                    },
                    chain,
                ));
            }
        }
        Ok((
            ResolvedRun {
                outcome: Outcome::Nothing,
                activation,
            },
            chain,
        ))
    }

    /// The single display source for prompts and notes. A normal Top effect keeps its original
    /// printed card even if a preceding step evolves or de-digivolves the same instance. Other
    /// relations display the current actor and keep their inherited/link/granted/invoked donor
    /// separately. `printed_fallback` permits a continuation after its actor left the field.
    pub(super) fn run_display_source(
        &self,
        site: &RunSite,
        printed_fallback: bool,
    ) -> Option<CardId> {
        if site.eff.active_at == ActiveAt::Top
            && !site.display_actor
            && let Some(card) = &site.off_field_source
        {
            return Some(card.clone());
        }
        match site.self_iid {
            Some(iid) => self.top_face(iid).or(if printed_fallback {
                site.off_field_source.clone()
            } else {
                None
            }),
            None => site
                .event
                .single_deletion()
                .filter(|d| {
                    site.eff.when == When::OnDeletion
                        && site.eff.active_at.live_in_battle_area()
                        && !d.top.is_empty()
                })
                .map(|d| d.top.clone())
                .or_else(|| site.off_field_source.clone()),
        }
    }

    /// A child run temporarily owns its ops; a parent's subsequent Then uses its original root.
    /// Restore before propagating NeedDecision, just as the op-frame stack unwinds on a pause.
    pub(super) fn apply_in_run<T>(
        &mut self,
        site: &RunSite,
        apply: impl FnOnce(&mut Self) -> Result<T, NeedDecision>,
    ) -> Result<T, NeedDecision> {
        self.begin_run(&site.scope);
        let previous = self.applying_read_root;
        let previous_completion = self.applying_completion_root;
        self.applying_read_root = site.scope.read_root.get();
        self.applying_completion_root = if site.invoked_program.is_some() {
            site.parent_completion_root
        } else if site.eff.when.category() == Category::Immediate {
            previous_completion
        } else {
            previous_completion.or(site.scope.read_root.get())
        };
        let result = apply(self);
        self.applying_completion_root = previous_completion;
        self.applying_read_root = previous;
        result
    }

    pub(super) fn begin_run(&mut self, scope: &RunScope) {
        if scope.read_root.get().is_none() {
            self.read_invocations += 1;
            scope.read_root.set(Some(self.read_invocations));
            scope.baseline_sequence.set(self.game.next_pending_sequence);
        }
        if let Some(p) = &mut self.probe {
            if p.asking_read_scope.is_none() && p.after_answer(self.used) {
                p.asking_read_scope = scope.read_root.get().map(|root| (root, root));
            }
            if p.asking_read_scope.map(|s| s.0) == scope.read_root.get() {
                p.baseline_sequence = Some(scope.baseline_sequence.get());
            }
        }
        self.restrict_probe_pending();
    }

    fn complete_run(&mut self, scope: &RunScope) -> Result<(), NeedDecision> {
        let selected = self.probe.as_ref().is_some_and(|p| {
            p.effect_stop
                && p.after_answer(self.used)
                && p.asking_read_scope.map(|s| s.0) == scope.read_root.get()
        });
        if !selected {
            return Ok(());
        }
        if self
            .applying_completion_root
            .is_some_and(|parent| Some(parent) != scope.read_root.get())
            && let Some(probe) = &self.probe
        {
            return Err(probe.pause(&PROBE_EFFECT));
        }
        self.restrict_probe_pending();
        self.settle()?;
        // Winner/empty-drain paths may finish without visiting the normal stable branch.
        if let Some(p) = &self.probe {
            return Err(p.pause(&PROBE_EFFECT));
        }
        Ok(())
    }

    pub(super) fn run_hand_index(&self, site: &RunSite) -> Option<usize> {
        match self.run_deletion_source(site) {
            Some(ZoneAnchor::Hand { owner, ix }) if owner == site.controller => Some(ix),
            Some(_) => None,
            None => site.activating_hand_idx,
        }
    }

    pub(super) fn run_deletion_source(&self, site: &RunSite) -> Option<ZoneAnchor> {
        let anchor = site.deletion_source?;
        let Some((zone, _)) = anchor.slot() else {
            return Some(anchor);
        };
        let current = site.source_ref.and_then(|reference| {
            (0..zone_exit::zone_len(self.game, zone)?)
                .find(|&index| zone_exit::card_ref_at(self.game, zone, index) == Some(reference))
        });
        Some(current.map_or(ZoneAnchor::Departed, |index| ZoneAnchor::at(zone, index)))
    }

    pub(super) fn run_security_slot(&self, site: &RunSite) -> Option<(Pid, usize)> {
        match self.run_deletion_source(site) {
            Some(ZoneAnchor::Security { owner, ix }) => Some((owner, ix)),
            Some(_) => None,
            None => site.security_slot,
        }
    }

    /// Continue on the post-op board with the same source and answer cursor. Only step 1
    /// receives the activation pre-answer; display preserves printed or actor/donor identity.
    fn run_then(
        &mut self,
        site: &RunSite,
        then: ThenFn,
        applied: &Applied,
        rules_source: Option<EffectSource<'_>>,
    ) -> Result<Outcome, NeedDecision> {
        let printed_on = self.run_printed_on(site);
        let source = self.run_display_source(site, true);
        {
            self.read_invocations += 1;
        }
        let reads = self
            .probe
            .as_ref()
            .filter(|p| p.hidden_stop && p.read_stop)
            .map(|p| {
                crate::state::ProbeReads::new(
                    p.chooser,
                    p.answer_index,
                    self.used,
                    p.deep
                        || p.asking_read_scope
                            .is_some_and(|(root, _)| site.scope.read_root.get() == Some(root)),
                )
            });
        let ctx = Ctx::new(
            &*self.game,
            self.registry,
            site.self_iid,
            source,
            site.controller,
            site.event.clone(),
            site.eff.when,
            printed_on,
            self.run_security_slot(site),
            self.run_hand_index(site),
            self.answers,
            self.used,
        )
        .with_read_root(site.scope.read_root.get())
        .with_rules_source(rules_source)
        .with_effect_ref(
            site.program
                .as_deref()
                .and_then(|card| self.registry.get(card))
                .and_then(|card| card.effect_ref_for(site.eff)),
        )
        .with_deletion_source(self.run_deletion_source(site))
        .with_decisions(&self.decisions, site.decision_scope);
        let ctx = ctx
            .with_probe_reads(reads.as_ref())
            .with_read_fault(Some(&self.fault));
        let answer_start = self.used;
        let mut result = then(&ctx, applied);
        if ctx.cursor() > answer_start {
            site.scope.last_answer.set(ctx.cursor().checked_sub(1));
        }
        if let (Err(pause), Some(cause)) = (&mut result, &site.pause_cause) {
            cause.stamp(&mut pause.0);
        }
        if result.is_err() {
            self.asking_read_scope = Some((
                site.scope.read_root.get().unwrap_or(self.read_invocations),
                self.read_invocations,
            ));
        }
        self.used = ctx.cursor();
        if reads.as_ref().is_some_and(|r| r.stopped.get())
            && let Some(probe) = &mut self.probe
        {
            probe.hidden_exit = true;
            probe.stopped_before_answer = reads.as_ref().is_some_and(|r| r.before_answer.get());
            return Err(probe.pause(&PROBE_UNKNOWN));
        }
        self.flush_inspections();
        result
    }

    /// The card an inherited / link box is printed on, TAGGED with which of the two it is
    /// (§4-3-5: a link card is not a digivolution source, so one untagged "inherited from"
    /// channel would mislabel it). Display only — the prompt's `inherited_from` + `link`.
    /// The single derivation: every run and every dry-run probe reads the relation here.
    ///
    /// `off_field` is the site's own card, and it is the ONLY answer once the host is gone: an
    /// `[On Deletion]` box — inherited (§15-3-4) or `[Link Effect]` (Q5648) — resolves with
    /// `iid: None`, and both stack scans below need a live instance. Every such site keys the
    /// pending/run on the very card the box is printed on, so no scan is needed there.
    fn printed_on(
        &self,
        eff: &'static Effect,
        iid: Option<Iid>,
        off_field: Option<&CardId>,
    ) -> Option<PrintedOn> {
        match eff.active_at {
            // `Breeding` is the breeding area's inherited scope (§4-3-3), so it is attributed the
            // same way: the prompt shows the stack's face and names the digivolution card the box
            // is printed on. Without this a breeding rescue window would name only the Digimon
            // hatched over the egg.
            ActiveAt::Inherited | ActiveAt::Breeding => match iid {
                Some(i) => self.inherited_source_card(i, eff).map(PrintedOn::inherited),
                None => off_field.cloned().map(PrintedOn::inherited),
            },
            ActiveAt::Link => match iid {
                Some(i) => self.link_source_card(i, eff).map(PrintedOn::link),
                None => off_field.cloned().map(PrintedOn::link),
            },
            _ => None,
        }
    }

    /// [`Self::printed_on`] for a run site.
    pub(super) fn run_printed_on(&self, site: &RunSite) -> Option<PrintedOn> {
        if site.eff.active_at == ActiveAt::Top
            && let Some(donor) = &site.invoked_program
            && self.run_display_source(site, true).as_ref() != Some(donor)
        {
            return Some(PrintedOn::invoked(donor.clone()));
        }
        self.printed_on(site.eff, site.self_iid, site.off_field_source.as_ref())
    }

    fn run_at_inner(
        &mut self,
        site: &RunSite,
        // The picker-derived activation-gate pre-answer (see [`Ctx::activation_gate`]).
        // `Some(_)` only from `run_effect_gated` / the reaction menus; every other run threads `None`.
        gate_preanswer: Option<bool>,
        rules_source: Option<EffectSource<'_>>,
    ) -> Result<Outcome, NeedDecision> {
        let eff = site.eff;
        // Name the card the asking effect is PRINTED on when it isn't the acting instance's top:
        // an inherited (digivolution-source) effect → the under-stack card; a `[Link Effect]` →
        // the link card. The prompt shows "this Digimon's effect, from X" so the player can read
        // where it came from — tagged with WHICH relation, since §4-3-5 link cards are not
        // digivolution sources.
        let printed_on = self.run_printed_on(site);
        let source = self.run_display_source(site, false);
        self.begin_run(&site.scope);
        let reads = self
            .probe
            .as_ref()
            .filter(|p| p.hidden_stop && p.read_stop)
            .map(|p| {
                crate::state::ProbeReads::new(
                    p.chooser,
                    p.answer_index,
                    self.used,
                    p.deep
                        || p.asking_read_scope
                            .is_some_and(|(root, _)| site.scope.read_root.get() == Some(root)),
                )
            });
        let mut ctx = Ctx::new(
            &*self.game,
            self.registry,
            site.self_iid,
            source,
            site.controller,
            site.event.clone(),
            eff.when,
            printed_on,
            self.run_security_slot(site),
            self.run_hand_index(site),
            self.answers,
            self.used,
        );
        {
            ctx = ctx
                .with_read_root(site.scope.read_root.get())
                .with_probe_reads(reads.as_ref())
                .with_read_fault(Some(&self.fault));
        }
        if gate_preanswer.is_some() {
            ctx = ctx.with_gate_preanswer(gate_preanswer);
        }
        let program = site
            .program
            .as_deref()
            .and_then(|card| self.registry.get(card));
        ctx = ctx
            .with_rules_source(rules_source)
            .with_effect_ref(program.and_then(|card| card.effect_ref_for(eff)))
            .with_deletion_source(self.run_deletion_source(site))
            .with_decisions(&self.decisions, site.decision_scope);
        let eligible = eff.condition.is_none_or(|c| c.at_activation(&ctx));
        if reads.as_ref().is_some_and(|r| r.stopped.get())
            && let Some(probe) = &mut self.probe
        {
            self.used = ctx.cursor();
            probe.hidden_exit = true;
            probe.stopped_before_answer = reads.as_ref().is_some_and(|r| r.before_answer.get());
            return Err(probe.pause(&PROBE_UNKNOWN));
        }
        if !eligible {
            return Ok(Outcome::Nothing); // §15-1: activates, no ops
        }
        let answer_start = self.used;
        let ctx = crate::ActivationCtx::new(ctx);
        let mut result = if eff.under_tamer_stage().is_some() && gate_preanswer == Some(false) {
            Ok(Outcome::Nothing)
        } else {
            eff.run(&ctx, &RunPermit { _private: () })
                .map(|outcome| ctx.lower_outcome(outcome))
        };
        if ctx.cursor() > answer_start {
            site.scope.last_answer.set(ctx.cursor().checked_sub(1));
        }
        if let (Err(pause), Some(cause)) = (&mut result, &site.pause_cause) {
            cause.stamp(&mut pause.0);
        }
        if result.is_err() {
            self.asking_read_scope = Some((
                site.scope.read_root.get().unwrap_or(self.read_invocations),
                self.read_invocations,
            ));
        }
        self.used = ctx.cursor();
        if reads.as_ref().is_some_and(|r| r.stopped.get())
            && let Some(probe) = &mut self.probe
        {
            self.used = ctx.cursor();
            probe.hidden_exit = true;
            probe.stopped_before_answer = reads.as_ref().is_some_and(|r| r.before_answer.get());
            return Err(probe.pause(&PROBE_UNKNOWN));
        }
        self.flush_inspections();
        result
    }

    /// The digivolution-source card under `iid` that owns inherited effect `eff` (matched by
    /// identity — `eff` points into exactly one card's `def.effects`). For the prompt's
    /// `inherited_from`; `None` if not found.
    pub(super) fn inherited_source_card(&self, iid: Iid, eff: &'static Effect) -> Option<CardId> {
        let (p, zone, ix) = crate::find_field_instance(&*self.game, iid)?;
        let player = self.game.players.get(p)?;
        let stack = match zone {
            FieldZone::Battle => &player.battle.get(ix)?.stack,
            FieldZone::Breeding => &player.breeding.get(ix)?.stack,
        };
        let top = stack.len().saturating_sub(1);
        for (i, card) in stack
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.face_up_copy().map(|c| (i, c)))
        {
            if i == top {
                continue; // inherited effects come from a source card, never the top
            }
            if self
                .registry
                .get(card)
                .is_some_and(|def| def.effects.iter().any(|e| std::ptr::eq(e, eff)))
            {
                return Some(card.number().clone());
            }
        }
        None
    }

    /// The ＜Link＞ card on `iid` that owns `[Link Effect]eff` (matched by identity) —
    /// for the prompt's `inherited_from`, so a granted link effect (ST22-08's end-of-turn attack)
    /// shows the LINK card as its source, not the host's top. Mirrors [`inherited_source_card`] but
    /// scans `links` (link effects act with the HOST as the instance — see `collect_responders`).
    pub(super) fn link_source_card(&self, iid: Iid, eff: &'static Effect) -> Option<CardId> {
        let (p, ix) = find_instance(&*self.game, iid)?;
        for card in &self.game.players[p].battle[ix].links {
            if self
                .registry
                .get(card)
                .is_some_and(|def| def.effects.iter().any(|e| std::ptr::eq(e, eff)))
            {
                return Some(card.number().clone());
            }
        }
        None
    }

    // ── scan / order ──

    /// §15-8-5: frozen participants, live processing conditions, turn-player priority.
    pub(super) fn next_immediate<'p>(
        &mut self,
        programs: impl IntoIterator<Item = (&'p Responder, &'p Event)>,
        declined: &mut [bool; 2],
        prompt: &PromptText,
    ) -> Result<Option<(usize, Option<bool>)>, NeedDecision> {
        if self.game.result.is_some() {
            return Ok(None);
        }
        let candidates = self.immediate_candidates(programs)?;
        self.select_immediate(candidates, declined, prompt)
    }

    /// §3-1-3-1 / §15-4-4: same-area reordering keeps the source; departure ends its lifetime.
    pub(super) fn security_responder_slot(&self, r: &Responder) -> Option<(Pid, usize)> {
        let Some(ZoneAnchor::Security { owner, .. }) = r.anchor else {
            return None;
        };
        let Some(EffectOrigin::Card(reference)) = r.origin.as_ref() else {
            return None;
        };
        let index = self
            .game
            .players
            .get(owner)?
            .security
            .iter()
            .position(|slot| slot.faceup && slot.card.identity == *reference)?;
        Some((owner, index))
    }

    pub(super) fn immediate_candidates<'p>(
        &mut self,
        programs: impl IntoIterator<Item = (&'p Responder, &'p Event)>,
    ) -> Result<Vec<ImmediateCandidate>, NeedDecision> {
        let query = self.next_read_query();
        let reads = self.live_reads(Some(query), false);
        let mut candidates = Vec::new();
        for (index, (r, event)) in programs.into_iter().enumerate() {
            let Some(eff) = self.resolve(&r.source, r.effect_idx) else {
                continue;
            };
            if r.iid
                .is_some_and(|id| self.find_field_instance(id).is_none())
                || self.at_cap(&r.source, r.effect_idx, eff, r.origin.clone())
            {
                continue;
            }
            if let Some(iid) = r.iid {
                let held = self.read_query_with(reads.as_ref(), |reader| {
                    reader.owns_effect(iid, &r.source, r.effect_idx, r.origin.clone(), eff)
                        && !reader.granted_box_is_dormant(
                            iid,
                            &r.source,
                            r.effect_idx,
                            r.granter,
                            r.origin.as_ref(),
                            r.granted_source,
                        )
                })?;
                if !held {
                    continue;
                }
            }
            let mut site = RunSite::new(
                eff,
                r.iid,
                Some(r.source.clone()),
                r.controller,
                event.clone(),
            );
            if matches!(r.anchor, Some(ZoneAnchor::Security { .. })) {
                let Some(slot) = self.security_responder_slot(r) else {
                    continue;
                };
                site = site.at_security(slot, self.game);
            }
            if !EffectProbe::decision(self, r.controller, reads.as_ref())
                .immediate_from(
                    site,
                    Some(r.effect_source(eff, self.board(self.game.turn), self.registry)),
                )
                .is_proven_dead()
            {
                candidates.push(ImmediateCandidate {
                    position: index,
                    controller: r.controller,
                    source: r.source.clone(),
                    option: self.effect_reaction_option(r.origin.clone(), r.iid, &r.source, eff),
                });
            }
        }
        self.finish_live_reads(reads.as_ref())?;
        Ok(candidates)
    }

    pub(super) fn select_immediate(
        &mut self,
        mut candidates: Vec<ImmediateCandidate>,
        declined: &mut [bool; 2],
        prompt: &PromptText,
    ) -> Result<Option<(usize, Option<bool>)>, NeedDecision> {
        let Some(controller) = [self.game.turn, 1 - self.game.turn]
            .into_iter()
            .find(|p| candidates.iter().any(|r| r.controller == *p))
        else {
            return Ok(None);
        };
        candidates.retain(|r| r.controller == controller);
        let Some(first) = candidates.first() else {
            return Ok(None);
        };
        if declined[controller] {
            return Ok(Some((first.position, Some(false))));
        }
        if candidates.len() == 1 {
            return Ok(Some((first.position, None)));
        }
        let options = candidates.iter().map(|r| r.option.clone()).collect();
        let picked = self.ask_reaction(controller, &first.source, prompt, options, &[])?;
        if let Some(selected) = candidates.get(picked) {
            Ok(Some((selected.position, Some(true))))
        } else {
            declined[controller] = true;
            Ok(Some((first.position, Some(false))))
        }
    }

    pub(super) fn emit_trigger(
        &mut self,
        event: Event,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if self.game.result.is_some() {
            return Ok(());
        }
        self.refresh_persistent_order()?;
        // Q4718: suppress only the subject's OnPlay; separate play broadcasts still fire.
        if matches!(event, Event::Played { .. } | Event::InvokedOnPlay { .. })
            && let Some(iid) = event.subject()
            && self.read_query(|reader| reader.on_play_effects_blocked(iid))?
        {
            return Ok(());
        }
        for r in self.read_query(|reader| reader.collect_responders(&event, Category::Trigger))? {
            let added_timing = self
                .resolve(&r.source, r.effect_idx)
                .filter(|eff| !event.matches_effect(eff.when))
                .map(|_| event.matches());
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
                generation,
                owned_scan: r.owned,
                added_timing,
                granter: r.granter,
                granted_source: r.granted_source,
                anchor: r.anchor,
                kind: PendingKind::Effect,
            })?;
        }

        Ok(())
    }

    /// Broadcast and observer sweeps use the same field ownership set as subject triggers.
    pub(super) fn scan_instance_for_when(
        &self,
        inst: &Instance,
        want: When,
        controller: Pid,
        event: &Event,
        generation: u32,
        out: &mut Vec<PendingEffect>,
    ) {
        let mut responders = Vec::new();
        Reader::on(self.board(self.game.turn), self.registry).collect_field_responders(
            want,
            want.category(),
            Some(inst.iid),
            &mut responders,
        );
        for responder in responders {
            out.push(PendingEffect {
                display_grant: responder.display_grant.clone(),
                processing: None,
                prior_position: None,
                origin: responder.origin,
                sequence: 0,
                iid: responder.iid,
                source: responder.source,
                effect_idx: responder.effect_idx,
                controller,
                event: event.clone(),
                generation,
                owned_scan: responder.owned,
                added_timing: None,
                granter: responder.granter,
                granted_source: responder.granted_source,
                anchor: responder.anchor,
                kind: PendingKind::Effect,
            });
        }
    }

    /// The BREEDING-area twin of [`Self::scan_instance_for_when`], for the bespoke
    /// broadcast sweeps that walk the field themselves instead of going through
    /// [`Self::collect_responders`]. Position matters here exactly as it does in the battle area
    /// (§4-3-3): [`ActiveAt::live_in_breeding_at`] is the shared location test. `owned_scan`
    /// is `false` for the same reason the breeding responders are: §15-4-4's re-verification reads
    /// the BATTLE area, which is not where these boxes live.
    fn scan_breeding_instance_for_when(
        &self,
        inst: &Instance,
        want: When,
        controller: Pid,
        event: &Event,
        generation: u32,
        out: &mut Vec<PendingEffect>,
    ) {
        let top = inst.stack.len().saturating_sub(1);
        for (i, card) in inst
            .stack
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.face_up_copy().map(|c| (i, c)))
        {
            let Some(def) = self.registry.get(card) else {
                continue;
            };
            for (idx, eff) in def.effects.iter().enumerate() {
                if eff.active_at.live_in_breeding_at(i == top) && eff.when.responds_to(want) {
                    out.push(PendingEffect {
                        display_grant: None,
                        processing: None,
                        prior_position: None,
                        origin: Some(EffectOrigin::Card(card.identity)),
                        sequence: 0,
                        iid: Some(inst.iid),
                        source: card.number().clone(),
                        effect_idx: idx,
                        controller,
                        event: event.clone(),
                        generation,
                        owned_scan: true,
                        added_timing: None,
                        granter: None,
                        granted_source: None,
                        anchor: None,
                        kind: PendingKind::Effect,
                    });
                }
            }
        }
    }

    pub(super) fn emit_deleted_another(
        &mut self,
        actor: Iid,
        deleted: Vec<Iid>,
        cause: Cause,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if !deleted.is_empty() && self.read_query(|reader| reader.is_field_digimon(actor))? {
            self.emit_trigger(
                Event::DeletedAnother {
                    iid: actor,
                    deleted,
                    cause,
                },
                generation,
            )?;
        }

        Ok(())
    }

    /// Enqueue the deletion's derived triggers (§15-8-3-5). Three timings share the one
    /// `Event::Deleted`:
    /// * the deleted card's own printed `[On Deletion]` (`When::OnDeletion`, self — the instance is
    ///   already gone so it can't be re-scanned; we enqueue from its former `stack`),
    /// * M7 (ST14-07): a GRANTED `[On Deletion]` `installed` onto the deleted instance (§15-13 —
    ///   scanned like a printed effect; e.g. Baalmon "gains '[On Deletion] …' until …"), and
    /// * every SURVIVING instance's worded `When::OnAnyDeletion` (M1 — "when a Digimon is
    ///   deleted …", scanned Top + Inherited; the effect's `run` scopes it via the event's
    ///   `owner`/`cause`).
    ///
    /// `stack_slots` parallels `stack` — each card's TRASH slot as
    /// `trash_whole_stack` pushed it (`None` = a token that left the game). §15-8-3-5 ("if
    /// triggered by deletion, it becomes pending on the card that was the TOP card of the
    /// original stack" — ruling ㊳, 2026-08-25): EVERY pending this deletion triggers on the
    /// deleted Digimon itself — printed top, inherited (§15-3-2: an inherited effect IS the
    /// Digimon's effect), absorbed, link, granted, board-granted, and the §16-27/§16-43
    /// keyword reactions — anchors to the TOP card's trash slot. Q6866 confirms the wholesale
    /// kill: once the top card leaves the trash, "the other effects on this card that were
    /// pending activation can no longer activate".
    #[allow(clippy::too_many_arguments)] // distinct deletion-context parameters, not a bag
    pub(super) fn enqueue_deletion_triggers(
        &mut self,
        stack: &[StackCard],
        links: &[CardInstance],
        stack_slots: &[Option<usize>],
        owner: Pid,
        iid: Iid,
        cause: Cause,
        had_fortitude: bool,
        had_ascension: bool,
        retaliation_target: Option<Iid>,
        had_digivolution_cards: bool,
        // Whether the deleted instance was a §4-3-1 field Digimon, captured live for the
        // same reason `had_fortitude` is — see the ＜Fortitude＞/＜Ascension＞ gate at the tail.
        was_field_digimon: bool,
        facts: Option<CardAtEvent>,
        by: Option<EventEffect>,
        battle_opponent: Option<BattleCounterpart>,
        held_effects: &[Responder],
        generation: u32,
    ) -> Result<Deletion, NeedDecision> {
        let slot_anchor = |slot: Option<&Option<usize>>| {
            slot.copied()
                .flatten()
                .map(|ix| ZoneAnchor::Trash { owner, ix })
        };
        // Round 3 (B3, recorded fail-open): a TOKEN top leaves the game instead of the trash
        // (§4-21), so `top_anchor` is `None` and every pending of this deletion rides
        // anchor-less — it then never dies by zone exit (the legacy behaviour), where
        // §15-8-3-5's carrier having LEFT THE GAME arguably reads as Departed-at-birth.
        // Unreachable-ish today (no token carries dv cards / [On Deletion] boxes); if one
        // ever does, take the fail-open-vs-stillborn question to a user ruling (ledgered in
        // the spec round-3 log).
        let top_anchor = slot_anchor(stack_slots.last());
        let top = stack
            .last()
            .and_then(|c| c.face_up().cloned())
            .unwrap_or_default();
        let top_ix0 = stack.len().saturating_sub(1);
        let facts = facts.map(|mut facts| {
            facts.trashed_under_cards = stack_slots
                .iter()
                .take(top_ix0)
                .filter_map(|slot| {
                    self.game
                        .players
                        .get(owner)?
                        .trash
                        .get((*slot)?)
                        .map(|card| card.identity)
                })
                .collect();
            facts
        });
        let deletion = Deletion {
            battle_opponent,
            iid,
            top: top.clone(),
            owner,
            cause,
            // N7 + round 3 (A2): "had digivolution cards" counts the FACE-DOWN
            // pile too (§4-3-2 counts them; `digivolution_card_count` is the same-rule
            // precedent) — computed in `delete` while the instance still held both piles.
            had_digivolution: had_digivolution_cards,
            // Q6173: formerly face-down materials are public after being trashed.
            digivolution_cards: stack
                .iter()
                .take(top_ix0)
                .map(|c| c.card.number().clone())
                .collect(),

            facts,
            by,
        };
        let event = Event::Deleted {
            members: vec![deletion.clone()],
        };
        let mut queued: Vec<PendingEffect> = Vec::new();
        // Q1979: use the effects held before any member of this batch left.
        for responder in held_effects {
            let prior_position = Self::stack_copy_position(stack, responder.origin.clone())
                .or_else(|| {
                    let Some(EffectOrigin::Card(copy)) = responder.origin else {
                        return None;
                    };
                    links
                        .iter()
                        .position(|card| card.identity == copy)
                        .map(|index| {
                            Self::position_label(
                                ["Link card", "リンクカード", "連線卡", "链接卡"],
                                index,
                            )
                        })
                });
            queued.push(PendingEffect {
                display_grant: responder.display_grant.clone(),
                processing: None,
                prior_position,
                origin: responder.origin.clone(),
                sequence: 0,
                iid: None,
                source: responder.source.clone(),
                effect_idx: responder.effect_idx,
                controller: owner,
                event: event.clone(),
                generation,
                owned_scan: false,
                added_timing: None,
                granter: responder.granter,
                granted_source: responder.granted_source,
                anchor: top_anchor,
                kind: PendingKind::Effect,
            });
        }
        if let Some(target) = retaliation_target {
            queued.push(PendingEffect {
                display_grant: None,
                processing: None,
                prior_position: None,
                origin: None,
                sequence: 0,
                iid: None,
                source: top.clone(),
                effect_idx: 0,
                controller: owner,
                event: event.clone(),
                generation,
                owned_scan: false,
                added_timing: None,
                granter: None,
                granted_source: None,
                anchor: top_anchor,
                kind: PendingKind::Retaliation { target },
            });
        }
        // §16-27 ＜Fortitude＞ / §16-43 ＜Ascension＞ (round 2, Q6866/Q6815/Q3648): both
        // are TRIGGER-type keywords of this same deletion timing, so they queue INTO this
        // §15-4-3 family instead of resolving inline first — "the effects trigger
        // simultaneously, so the player can choose the activation order" (Q6866). Queued at
        // the tail so the unasked default order (a lone-option batch, the bot's AskEach)
        // resolves the card's own `[On Deletion]` boxes before the keyword moves the card out
        // of the trash — the order that destroys nothing; the picker offers the other order.
        // `had_*` were captured while the instance was still live (a granted keyword can't be
        // re-read after removal); the §16-27 "with digivolution cards" gate (incl. the
        // face-down slots, §4-3-2 — threaded as `had_digivolution_cards`) and the Digimon
        // subject gate are enqueue-time facts of the deletion. A token top has no trash
        // slot (`top_anchor: None`) — nothing to replay/ascend, so nothing queues.
        if let Some(anchor) = top_anchor {
            // §16-27 "when a DIGIMON … is deleted" / §16-43 "when this DIGIMON is deleted"
            // — both keywords say "Digimon", not "Digimon card" (ADR-0010), so the subject gate is
            // the §4-3-1 current-state question (a field DigiEgg counts; so does a Tamer an effect
            // treats as a Digimon). Asked of the LIVE instance before it left (`was_field_digimon`)
            // — the trashed top card is a loose card that no longer carries the marker. Guards a
            // granted keyword on a deleted plain TAMER from wrongly replaying/ascending it
            // (round 3 A2: the Fortitude arm lacked this gate and a probe replayed a Tamer).
            let top_is_digimon = was_field_digimon;
            if had_fortitude && top_is_digimon && had_digivolution_cards {
                queued.push(PendingEffect {
                    display_grant: None,
                    processing: None,
                    prior_position: None,
                    origin: None,
                    sequence: 0,
                    iid: None,
                    source: top.clone(),
                    effect_idx: 0,
                    controller: owner,
                    event: event.clone(),
                    generation,
                    owned_scan: false,
                    added_timing: None,
                    granter: None,
                    granted_source: None,
                    anchor: Some(anchor),
                    kind: PendingKind::Fortitude,
                });
            }
            if had_ascension && top_is_digimon {
                queued.push(PendingEffect {
                    display_grant: None,
                    processing: None,
                    prior_position: None,
                    origin: None,
                    sequence: 0,
                    iid: None,
                    source: top.clone(),
                    effect_idx: 0,
                    controller: owner,
                    event: event.clone(),
                    generation,
                    owned_scan: false,
                    added_timing: None,
                    granter: None,
                    granted_source: None,
                    anchor: Some(anchor),
                    kind: PendingKind::Ascension,
                });
            }
        }
        self.queue_effects(queued)?;

        Ok(deletion)
    }

    pub(super) fn enqueue_deletion_observers(
        &mut self,
        members: Vec<Deletion>,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if members.is_empty() {
            return Ok(());
        }
        let event = Event::Deleted { members };
        let mut queued = Vec::new();
        for (player, state) in self.game.players.iter().enumerate() {
            for instance in &state.battle {
                self.scan_instance_for_when(
                    instance,
                    When::OnAnyDeletion,
                    player,
                    &event,
                    generation,
                    &mut queued,
                );
            }
        }
        self.queue_effects(queued)
    }

    /// M1 (ST14 Beelzemon trash-mill): enqueue the "when a card is trashed from your deck"
    /// triggers (§4-16). Two shapes share the one `Event::DeckTrashed`:
    /// * field reactors — every SURVIVING instance of the TRASHING `player` (scanned Top +
    ///   Inherited + installed) with `When::WhenTrashedFromDeck`; the `run` reads `ctx.game` for
    ///   the live trash count and gates `[Your Turn]`/`[All Turns]`/`[Once Per Turn]`. "your deck"
    ///   → only the trashing player's board reacts.
    /// * self-in-deck reactors — for EACH just-trashed `CardId`, that card's own
    ///   `When::WhenTrashedFromDeck` + `ActiveAt::Deck` effect (ST14-10/12 "When this card is
    ///   trashed from your deck …"), enqueued with `iid: None` (no field instance) once per copy.
    ///
    /// Called only from the deck→trash transition (`Op::TrashTopDeck`), never `[On Deletion]`.
    /// Each trashed card arrives WITH its trash slot, captured at the push — the
    /// self-in-deck pending anchors there (§15-4-4 / Q6819: leaving the trash kills it).
    pub(super) fn enqueue_deck_trashed_triggers(
        &mut self,
        player: Pid,
        trashed: &[(CardId, usize)],
        by: Option<EventEffect>,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if player >= self.game.players.len() {
            return Ok(());
        }
        let event = Event::DeckTrashed { player, by };
        let mut queued: Vec<PendingEffect> = Vec::new();
        for inst in &self.game.players[player].battle {
            self.scan_instance_for_when(
                inst,
                When::WhenTrashedFromDeck,
                player,
                &event,
                generation,
                &mut queued,
            );
        }
        // Self-in-deck reactors: each just-trashed card reacts to ITS OWN trashing.
        for (_, trash_ix) in trashed {
            let Some(card) = self.game.players[player].trash.get(*trash_ix) else {
                continue;
            };
            let Some(def) = self.registry.get(card) else {
                continue;
            };
            for (idx, eff) in def.effects.iter().enumerate() {
                if eff.when == When::WhenTrashedFromDeck && eff.active_at == ActiveAt::Deck {
                    queued.push(PendingEffect {
                        display_grant: None,
                        processing: None,
                        prior_position: None,
                        origin: Some(EffectOrigin::Card(card.identity)),
                        sequence: 0,
                        iid: None,
                        source: card.number().clone(),
                        effect_idx: idx,
                        controller: player,
                        event: event.clone(),
                        generation,
                        owned_scan: false,
                        added_timing: None,
                        granter: None,
                        granted_source: None,
                        anchor: Some(ZoneAnchor::Trash {
                            owner: player,
                            ix: *trash_ix,
                        }),
                        kind: PendingKind::Effect,
                    });
                }
            }
        }
        // G4 (BT14-077): the OPPONENT-side mirror — a `When::OpponentDeckTrashed` reactor on
        // the milled deck's OPPONENT's field ("when a card in your OPPONENT's deck is trashed"). A
        // SEPARATE `When` (not a `run`-side event-player check) so an own-side `WhenTrashedFromDeck`
        // reactor on this field is NEVER reached. `controller = opp` so the `run`'s `[Your Turn]`/OPT
        // scope to the reacting player. The exact mirror of M8 `OpponentCardAddedToHand`.
        let opp = 1 - player;
        if opp < self.game.players.len() {
            for inst in &self.game.players[opp].battle {
                self.scan_instance_for_when(
                    inst,
                    When::OpponentDeckTrashed,
                    opp,
                    &event,
                    generation,
                    &mut queued,
                );
            }
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// M4 (BT4-008/021/052/064/077): the ＜Digi-Burst＞-cost self-return sweep — the mirror
    /// of [`Self::enqueue_deck_trashed_triggers`]'s self-in-deck half, but over the digivolution
    /// cards just trashed as a ＜Digi-Burst＞ cost (§16-14). Each just-trashed card whose own
    /// `[Inherited]` effect carries `When::TrashedAsDigiBurstCost` is enqueued as PENDING (§15-8-3,
    /// `iid: None`) so the Digi-Burst effect resolves FIRST (Q1155), then the reactor returns that
    /// exact card from the trash to the hand. One pending per matching trashed copy, each carrying
    /// its own [`Event::TrashedAsDigiBurstCost`] `card`. A token already left the GAME (not the
    /// trash) — it is never in `trashed` (`trash_or_remove_stack` drops it), so it can't return.
    /// Each trashed card arrives WITH its trash slot (`None` = a token that left the
    /// game) — the self-return pending anchors there (§15-4-4 / Q6819).
    pub(super) fn enqueue_digiburst_trash_triggers(
        &mut self,
        owner: Pid,
        trashed: &[(CardInstance, Option<usize>)],
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if owner >= self.game.players.len() {
            return Ok(());
        }
        let mut queued: Vec<PendingEffect> = Vec::new();
        for (card, slot) in trashed {
            let Some(def) = self.registry.get(card) else {
                continue;
            };
            for (idx, eff) in def.effects.iter().enumerate() {
                if eff.when == When::TrashedAsDigiBurstCost && eff.active_at == ActiveAt::Inherited
                {
                    queued.push(PendingEffect {
                        display_grant: None,
                        processing: None,
                        prior_position: None,
                        origin: Some(EffectOrigin::Card(card.identity)),
                        sequence: 0,
                        iid: None,
                        source: card.number().clone(),
                        effect_idx: idx,
                        controller: owner,
                        event: Event::TrashedAsDigiBurstCost {
                            owner,
                            card: card.number().clone(),
                        },
                        generation,
                        owned_scan: false,
                        added_timing: None,
                        granter: None,
                        granted_source: None,
                        anchor: slot.map(|ix| ZoneAnchor::Trash { owner, ix }),
                        kind: PendingKind::Effect,
                    });
                }
            }
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// A1 (ST16 friendship trash-mill): enqueue the "[All Turns] when one of your effects trashes a
    /// card in your hand" triggers (§4-16-2). TWO shapes share the one [`Event::HandTrashedByEffect`],
    /// gated by `ActiveAt` exactly like [`Self::enqueue_deck_trashed_triggers`]'s deck mirror:
    /// * `ActiveAt::{Top,Inherited}` (+ installed) on a SURVIVING field instance of the TRASHING
    ///   `player` — the broadcast reactor (ST16-13/14); "your hand" scopes to that one player. Per
    ///   §4-27 / §15-5-2 a batch "trash up to N cards" = "a card" fires this ONCE (not per card).
    /// * M5 (BT6-078 SkullGreymon) — `ActiveAt::Hand` on each JUST-TRASHED card itself, a
    ///   self-in-trash reactor ("when you trash THIS card in your hand by effect …"), enqueued once
    ///   per trashed copy with `iid: None` (the card is in the trash, not on the field). The mirror of
    ///   the deck version's `ActiveAt::Deck` self shape.
    ///
    /// Triggers resolve as PENDING at the next §15-4 stable point — the cost-trash happens
    /// mid-resolution of an attacking / digivolving effect (§15-8-3), so this never synchronously
    /// re-enters the check loop. Called only from the hand→trash transition (`Op::TrashFromHand`),
    /// which threads the just-trashed cards. each card arrives WITH its trash slot,
    /// captured at the push — the M5 self-in-trash pending anchors there (§15-4-4 / Q6819).
    pub(super) fn enqueue_hand_trashed_triggers(
        &mut self,
        player: Pid,
        trashed: &[(CardId, usize)],
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if player >= self.game.players.len() {
            return Ok(());
        }
        // M2 (BT24-007): thread the just-trashed batch identity onto the event so a
        // "play 1 of them" reactor can locate exactly THESE cards in the trash.
        let event = Event::HandTrashedByEffect {
            player,
            cards: trashed.iter().map(|(c, _)| c.clone()).collect(),
        };
        let mut queued: Vec<PendingEffect> = Vec::new();
        for inst in &self.game.players[player].battle {
            self.scan_instance_for_when(
                inst,
                When::HandTrashedByEffect,
                player,
                &event,
                generation,
                &mut queued,
            );
        }
        // M5 (BT6-078): self-in-trash reactors — each just-trashed card reacts to ITS OWN
        // trashing via an `ActiveAt::Hand` `When::HandTrashedByEffect` effect (it now sits in the
        // trash, so `iid: None`). The exact mirror of `enqueue_deck_trashed_triggers`'s self-in-deck
        // (`ActiveAt::Deck`) half. The `ActiveAt::Hand` gate keeps the field shapes (Top/Inherited)
        // and the self shape disjoint, so neither double-fires.
        for (_, trash_ix) in trashed {
            let Some(card) = self.game.players[player].trash.get(*trash_ix) else {
                continue;
            };
            let Some(def) = self.registry.get(card) else {
                continue;
            };
            for (idx, eff) in def.effects.iter().enumerate() {
                if eff.when == When::HandTrashedByEffect && eff.active_at == ActiveAt::Hand {
                    queued.push(PendingEffect {
                        display_grant: None,
                        processing: None,
                        prior_position: None,
                        origin: Some(EffectOrigin::Card(card.identity)),
                        sequence: 0,
                        iid: None,
                        source: card.number().clone(),
                        effect_idx: idx,
                        controller: player,
                        event: event.clone(),
                        generation,
                        owned_scan: false,
                        added_timing: None,
                        granter: None,
                        granted_source: None,
                        anchor: Some(ZoneAnchor::Trash {
                            owner: player,
                            ix: *trash_ix,
                        }),
                        kind: PendingKind::Effect,
                    });
                }
            }
        }
        // (EX6-059 Barbamon): the OPPONENT-SIDE mirror — a `When::OpponentHandTrashedByEffect`
        // reactor on the hand-loser's OPPONENT's (the trashing player's) field ("when your opponent's
        // hand is trashed from"). A SEPARATE `When` (not a `run`-side event-player check) so an ST16/
        // BT24 own-side `HandTrashedByEffect` reactor sitting on this field is NEVER reached. Rides the
        // SAME `Event::HandTrashedByEffect`; `controller = opp` so the `run`'s `[All Turns]`/OPT scope
        // to the reacting player. Skipped for a 1-player edge.
        let opp = 1 - player;
        if opp < self.game.players.len() {
            for inst in &self.game.players[opp].battle {
                self.scan_instance_for_when(
                    inst,
                    When::OpponentHandTrashedByEffect,
                    opp,
                    &event,
                    generation,
                    &mut queued,
                );
            }
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// §15-5-2: all actual hand returns share one trigger condition.
    pub(super) fn enqueue_card_returned_to_hand_triggers(
        &mut self,
        members: Vec<ReturnedCard>,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if members.is_empty() {
            return Ok(());
        }
        let event = Event::CardReturnedToHand { members };
        let mut queued: Vec<PendingEffect> = Vec::new();
        for p in 0..self.game.players.len() {
            for inst in &self.game.players[p].battle {
                self.scan_instance_for_when(
                    inst,
                    When::WhenCardReturnedToHand,
                    p,
                    &event,
                    generation,
                    &mut queued,
                );
            }
        }
        // §15-4-5: a derived trigger needs its queue identity (`sequence`) to be settled inside the
        // window that produced it.
        self.queue_effects(queued)?;

        Ok(())
    }

    /// BT7-029/087: enqueue the "[Your Turn][Once Per Turn] when an effect adds a card
    /// to your hand" triggers (the mirror of [`Self::enqueue_hand_trashed_triggers`]). A BROADCAST
    /// reactor on a SURVIVING field instance of the player whose hand grew, scanned Top + Inherited +
    /// installed; "your hand" scopes to that one player (Q1658: the opponent's bounce of your Digimon
    /// to YOUR hand still counts as "an effect adds a card to your hand"). Per §4-27 / §15-5-2 a
    /// single op adding a batch of cards fires this ONCE (the text says "a card", not "each").
    ///
    /// No self-in-trash (`ActiveAt::Hand`) shape, unlike `enqueue_hand_trashed_triggers`: the added
    /// cards now sit in the HAND (a zone with no per-card field effects), so only field instances
    /// react. Triggers resolve as PENDING at the next §15-4 stable point (§15-8-3) — the hand-add
    /// usually happens mid-resolution of another effect, so this never synchronously re-enters.
    /// Called only from the EFFECT-driven hand-add op chokes (`source.is_some()`).
    pub(super) fn enqueue_card_added_to_hand_triggers(
        &mut self,
        player: Pid,
        count: usize,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if player >= self.game.players.len() {
            return Ok(());
        }
        let event = Event::CardAddedToHand { player, count };
        let mut queued: Vec<PendingEffect> = Vec::new();
        // Own-side (BT7 M10): a `When::CardAddedToHand` reactor on the hand-grower's own field —
        // unchanged. `controller = player` so the `run`'s `[Your Turn]`/own-hand scoping holds.
        for inst in &self.game.players[player].battle {
            self.scan_instance_for_when(
                inst,
                When::CardAddedToHand,
                player,
                &event,
                generation,
                &mut queued,
            );
        }
        // M8 (BT10-077): the OPPONENT-side mirror — a `When::OpponentCardAddedToHand`
        // reactor on the hand-grower's OPPONENT's field ("when an effect adds cards to your
        // OPPONENT's hand"). A SEPARATE `When` (not a `run`-side event-player check) so a BT7
        // own-side reactor sitting on this field is NEVER reached. `controller = opp` so the `run`'s
        // `[Opponent's Turn]`/OPT scope to the reacting player. Skipped for a 1-player edge.
        let opp = 1 - player;
        if opp < self.game.players.len() {
            for inst in &self.game.players[opp].battle {
                self.scan_instance_for_when(
                    inst,
                    When::OpponentCardAddedToHand,
                    opp,
                    &event,
                    generation,
                    &mut queued,
                );
            }
        }
        // §3-4-7 permits only explicitly breeding-scoped boxes to observe this event here.
        for (owner, side) in self.game.players.iter().enumerate() {
            for instance in &side.breeding {
                self.scan_breeding_instance_for_when(
                    instance,
                    if owner == player {
                        When::CardAddedToHand
                    } else {
                        When::OpponentCardAddedToHand
                    },
                    owner,
                    &event,
                    generation,
                    &mut queued,
                );
            }
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// NEW-1 (EX10 Appmon): the single "effects trashed ≥1 of `host`'s link cards" choke —
    /// called from the `Op::TrashLinks`/`Op::TrashLinkAt` executors when ≥1 link actually reached the
    /// trash. Fires the host's own `When::LinkCardsTrashed` (subject-keyed emit, Top + Inherited) AND
    /// the owner-board `When::AnyLinkCardsTrashed` observers. Enqueued PENDING (§15-8-3): the trash is
    /// usually a link-effect cost paid mid-attack/mid-resolution, so the reactor resolves at the next
    /// §15-4 stable point, never synchronously.
    pub(super) fn note_link_cards_trashed(
        &mut self,
        host: Iid,
        owner: Pid,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        self.emit_trigger(Event::LinkCardsTrashed { host, owner }, generation)?;
        self.enqueue_link_cards_trashed_observers(host, owner, generation)?;

        Ok(())
    }

    /// NEW-1: the owner-board half of `note_link_cards_trashed` — scan the link OWNER's
    /// battle instances (Top + Inherited + installed + Options-in-battle) for
    /// [`When::AnyLinkCardsTrashed`] (EX10-062 Yujin Ozora / EX10-070 God Grade Unleashed). Only that
    /// owner's board ("YOUR Digimon's link cards"). The host itself carries `When::LinkCardsTrashed`
    /// (not `AnyLinkCardsTrashed`) and rode the subject-keyed emit, so it never double-enqueues here.
    /// Mirrors [`Self::enqueue_won_battle_observers`].
    pub(super) fn enqueue_link_cards_trashed_observers(
        &mut self,
        host: Iid,
        owner: Pid,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if owner >= self.game.players.len() {
            return Ok(());
        }
        let event = Event::LinkCardsTrashed { host, owner };
        let mut queued: Vec<PendingEffect> = Vec::new();
        for inst in &self.game.players[owner].battle {
            self.scan_instance_for_when(
                inst,
                When::AnyLinkCardsTrashed,
                owner,
                &event,
                generation,
                &mut queued,
            );
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// NEW-9 (BT3-094 Ken): broadcast a battle win to the winner controller's OTHER
    /// instances for [`When::WhenAllyWinsBattle`]. [`Event::WonBattle`] is subject-keyed to the
    /// `winner` (the M-B self-trigger ST4-11/BT3-050/111 rely on — NOT broadcast), so
    /// `collect_responders` never reaches a Tamer/ally observer; this bespoke sweep scans the
    /// winner's controller's battle instances (Top + Inherited + installed, mirroring
    /// [`Self::enqueue_under_tamer_trashed_observers`]). Only that controller's board — "one of
    /// YOUR Digimon wins". Exact `When` match (not `responds_to`): a plain `WhenWinningBattle`
    /// stays a self-trigger. The winner has no `WhenAllyWinsBattle` box of its own (it carries
    /// `WhenWinningBattle`), so it is not skipped — it simply never matches here. Called from the
    /// single [`Event::WonBattle`] emit choke in `Sim::battle`, right after the self emit.
    pub(super) fn enqueue_won_battle_observers(
        &mut self,
        event: &Event,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        let Event::WonBattle { winner, .. } = event else {
            return Ok(());
        };
        let Some((player, _)) = self.find_instance(*winner) else {
            return Ok(()); // winner left the field (degenerate) → no observer sweep
        };
        let mut queued: Vec<PendingEffect> = Vec::new();
        for inst in &self.game.players[player].battle {
            self.scan_instance_for_when(
                inst,
                When::WhenAllyWinsBattle,
                player,
                event,
                generation,
                &mut queued,
            );
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// D1 (BT25-020 Marsmon): broadcast a battle WIN DETERMINATION to the winner
    /// controller's battle instances for [`When::WhenAllyBattleWinDetermined`] — the
    /// win-determination counterpart of [`Self::enqueue_won_battle_observers`] (which stays on
    /// the actual-deletion [`Event::WonBattle`]). Same delivery: [`Event::BattleWinDetermined`]
    /// is subject-keyed to the winner, so `collect_responders` never reaches another instance;
    /// this sweep scans the winner controller's OWN board — INCLUDING the winner itself (its
    /// plain `WhenBattleWinDetermined` box is a different `When`, so no double delivery), which
    /// is what lets BT25-020's single "any of your [TS] Digimon win" box cover its own wins.
    /// Called right after the self emit from BOTH chokes (`Sim::battle` §14 and the §13-1-8-3
    /// Security-Digimon battle in `Sim::security_check`).
    pub(super) fn enqueue_battle_win_determined_observers(
        &mut self,
        event: &Event,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        let Event::BattleWinDetermined { winner, .. } = event else {
            return Ok(());
        };
        let Some((player, _)) = self.find_instance(*winner) else {
            return Ok(()); // winner left the field (degenerate) → no observer sweep
        };
        let mut queued: Vec<PendingEffect> = Vec::new();
        for inst in &self.game.players[player].battle {
            self.scan_instance_for_when(
                inst,
                When::WhenAllyBattleWinDetermined,
                player,
                event,
                generation,
                &mut queued,
            );
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// M4 (BT11-088 Bagramon): broadcast "an opponent's Digimon (`digimon`, owned by
    /// `owner`) digivolved OR gained digivolution cards by an effect" to the OPPONENT-of-`owner`'s
    /// battle instances for [`When::WhenOpponentDigivolvesOrStackAdded`]. The event carriers
    /// ([`Event::Digivolved`] / [`Event::UnderPlaced`]) are subject-keyed to `digimon`, so
    /// `collect_responders` never reaches Bagramon (a separate instance) — this bespoke sweep does,
    /// mirroring [`Self::enqueue_won_battle_observers`]. Only the OPPONENT's board scans (the reactor
    /// is "an opponent's Digimon" relative to `digimon` — i.e. on the OTHER side from `owner`), and
    /// the affected Digimon's own side never reacts to its own digivolve here. Exact `When` match
    /// (not `responds_to`): a stand-alone `When`. Called right after the self emit from BOTH chokes
    /// (`Sim::emit_digivolved`, `Sim::emit_under_placed_typed`).
    pub(super) fn enqueue_opponent_digivolve_or_stack_add_observers(
        &mut self,
        digimon: Iid,
        owner: Pid,
        generation: u32,
        source_read_as_digimon: bool,
        source_is_tamer: bool,
    ) -> Result<(), NeedDecision> {
        // The observer side = the OPPONENT of the affected Digimon's owner. `owner ∈ {0,1}` from a
        // `find_instance`; guard defensively (no `-` underflow on a bad pid — out-of-range = no-op).
        if owner >= self.game.players.len() {
            return Ok(());
        }
        let observer_side = 1 - owner;
        let event = Event::OpponentDigivolvedOrStackAddedTo { digimon, owner };
        let mut queued: Vec<PendingEffect> = Vec::new();
        for inst in &self.game.players[observer_side].battle {
            self.scan_instance_for_when(
                inst,
                When::WhenOpponentDigivolvesOrStackAdded,
                observer_side,
                &event,
                generation,
                &mut queued,
            );
        }
        retain_digivolution_subject(
            &mut queued,
            self.registry,
            source_is_tamer,
            source_read_as_digimon,
        );
        self.queue_effects(queued)?;

        Ok(())
    }

    /// N6 (BT20-052 Oblivimon / BT20-055 Invisimon): the board-observer sweep for
    /// "[Your Turn] when YOUR Digimon check FACE-UP security cards, …". [`Event::SecurityChecked`] is
    /// subject-keyed to the checker (`attacker`), so `collect_responders` never reaches a SEPARATE
    /// observer instance — this bespoke sweep does, mirroring
    /// [`Self::enqueue_opponent_digivolve_or_stack_add_observers`]. Scans the CHECKER CONTROLLER's
    /// (`owner`'s) OWN battle instances (Top + Inherited + installed) for a
    /// [`When::WhenYouCheckFaceUpSecurity`] effect — INCLUDING the checker itself ("your Digimon"
    /// covers it, and its own self-trigger is the DISTINCT `When::SecurityChecked`, so no double-fire).
    /// Fired ONLY when the check looked at a face-up card (`face_up`): the When's contract is the
    /// face-up case, enforced here at dispatch (a face-down check enqueues nothing). Out-of-range
    /// owner = no-op.
    pub(super) fn enqueue_security_checked_observers(
        &mut self,
        attacker: Iid,
        owner: Pid,
        face_up: bool,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if !face_up || owner >= self.game.players.len() {
            return Ok(());
        }
        let event = Event::SecurityChecked {
            attacker,
            owner,
            face_up,
        };
        let mut queued: Vec<PendingEffect> = Vec::new();
        for inst in &self.game.players[owner].battle {
            self.scan_instance_for_when(
                inst,
                When::WhenYouCheckFaceUpSecurity,
                owner,
                &event,
                generation,
                &mut queued,
            );
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// M2 + M4: the SINGLE choke for "a card was placed under `host` as a
    /// digivolution card by `by`'s effect" (§15-5-3 / §15-8-3). Fires the host's subject-keyed
    /// [`When::WhenUnderPlaced`] self-trigger (via `emit_trigger`) AND the M4 broadcast observer
    /// sweep (the "an effect adds cards to an opponent's Digimon's digivolution cards" half of
    /// [`When::WhenOpponentDigivolvesOrStackAdded`]). Every under-add op routes here so both triggers
    /// stay single-sourced. Call ONCE per op after the cards land (the caller already gates on ≥1
    /// card actually placed).
    /// N3: the single under-add choke — `tamer` = the card just placed under `host` is a
    /// TAMER (so the host's egg evolution BT17-003/006 can scope "when an effect places a **Tamer**
    /// card …" AND the N3 board-observer sweep [`When::TamerUnderPlaced`], BT17-090, fires). G1
    /// `placed` = the exact card id(s) added to the stack (so a SELF-reactor can gate on
    /// their TRAIT, BT22-001/004/043/044/054), and `self_cycle` = the placement was `host` cycling
    /// its own top→bottom ([`crate::Op::PlaceOwnTopStackAsBottomDigivolution`], BT22-006's exact
    /// trigger). Every under-add op routes here so all four triggers (self `WhenUnderPlaced`, M4
    /// opponent-observer, N3 board-observer, Tamer-observer) stay single-sourced. Call ONCE per op
    /// after the cards land (the caller gates on ≥1 card actually placed).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_under_placed_typed(
        &mut self,
        host: Iid,
        by: Pid,
        tamer: bool,
        placed: PlacedUnder,
        self_cycle: bool,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<(), NeedDecision> {
        let by = placement_origin
            .effect
            .as_ref()
            .map_or(by, |effect| effect.controller);
        let event = Event::UnderPlaced {
            host,
            by,
            origin: placement_origin,
            tamer,
            placed: placed.named,
            face_down: placed.face_down,
            self_cycle,
        };
        self.emit_trigger(event.clone(), generation)?;
        // M4: the host whose stack grew — fire the opponent-observer sweep keyed to the host's owner.
        if let Some((owner, _)) = self.find_instance(host) {
            // A stack addition is not a digivolution, so no Digimon-subject box is at issue.
            self.enqueue_opponent_digivolve_or_stack_add_observers(
                host, owner, generation, true, false,
            )?;
            // N3: EVERY under-placement fires the GENERAL same-side board-observer sweep
            // (BT21-080 Hiro / BT21-090 Brothers) — a SEPARATE instance (Tamer OR Option-in-battle)
            // watching "cards placed under any of your Digimon". Distinct `When` from the host's
            // self-keyed `WhenUnderPlaced` (no double-fire). `placed`/`self_cycle` ride the payload
            // truthfully (EX5-065 Sayo & Koh gates on the ＜CS-cycle＞ `self_cycle: true`).
            self.enqueue_under_placed_observers(owner, &event, generation)?;
            // N3: a TAMER placed under one of `owner`'s Digimon — fire the Tamer-specific
            // board-observer sweep (BT17-090 Tomonori, `When::TamerUnderPlaced`).
            if tamer {
                self.enqueue_tamer_under_placed_observers(owner, &event, generation)?;
            }
        }

        Ok(())
    }

    /// N3 (BT21-080 Hiro Amanokawa / BT21-090 The Strongest of Brothers): the GENERAL
    /// board-observer sweep for "when effects place digivolution cards under ANY of your Digimon".
    /// [`Event::UnderPlaced`] is subject-keyed to `host`, so `collect_responders` never reaches a
    /// SEPARATE observer instance (a Tamer or an Option-in-battle) — this bespoke sweep does,
    /// mirroring [`Self::enqueue_tamer_under_placed_observers`] but firing on EVERY under-placement
    /// (not just a Tamer's) for [`When::AnyUnderPlaced`]. Scans the HOST OWNER's OWN battle instances
    /// (Top + Inherited + installed + Options-in-battle, all via `scan_instance_for_when`), keyed to
    /// that owner as `controller` — so the observer is always same-side as the host ("your Digimon").
    /// The HOST itself is NOT skipped: "any of your Digimon" covers it, and its own self-trigger is
    /// the DISTINCT [`When::WhenUnderPlaced`], so no double-fire. `by` rides the `Event::UnderPlaced`
    /// payload and is available to any handler that needs the placer's identity — but BT21-080/090 do
    /// NOT gate on it (their text says "effects" unqualified; the own-side scoping above is the only
    /// gate). 080 additionally filters on the host's [Gammamon]-text/[Hero] qualifier. `self_cycle`
    /// rides truthfully so an observer can tell a ＜CS-cycle＞ top-placement (EX5-065 Sayo & Koh gates
    /// on `self_cycle: true`) from a hand/trash under-placement. No-op if owner OOB.
    pub(super) fn enqueue_under_placed_observers(
        &mut self,
        owner: Pid,
        event: &Event,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if owner >= self.game.players.len() {
            return Ok(());
        }
        // The SAME event payload `emit_trigger` fired — the observer reads every field of the
        // placement that happened.
        let mut queued: Vec<PendingEffect> = Vec::new();
        for inst in &self.game.players[owner].battle {
            self.scan_instance_for_when(
                inst,
                When::AnyUnderPlaced,
                owner,
                event,
                generation,
                &mut queued,
            );
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// N4 (BT21-094 Armor Digivolution): the board-observer sweep for "[All Turns] when the
    /// top stacked card of any of your [Armor Form] Digimon is trashed". [`Event::TopCardTrashed`] is
    /// broadcast-shaped (no self-subject — the de-forming Digimon is NOT the observer), so it is
    /// dispatched ONLY here, mirroring [`Self::enqueue_under_placed_observers`]. Scans the OWNER's OWN
    /// battle instances (Top + Inherited + installed + Options-in-battle) for a [`When::TopCardTrashed`]
    /// effect — keyed to that owner as `controller` (the observer is always same-side: "your [Armor
    /// Form] Digimon"). `card` (the just-trashed top) rides the event so the `run` can read [Armor Form]
    /// from it (the host has already de-formed / left). Called ONLY from the single `Op::TrashTopOfStack`
    /// choke. Out-of-range owner = no-op.
    pub(super) fn enqueue_top_card_trashed_observers(
        &mut self,
        owner: Pid,
        card: CardId,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if owner >= self.game.players.len() {
            return Ok(());
        }
        let event = Event::TopCardTrashed { owner, card };
        let mut queued: Vec<PendingEffect> = Vec::new();
        for inst in &self.game.players[owner].battle {
            self.scan_instance_for_when(
                inst,
                When::TopCardTrashed,
                owner,
                &event,
                generation,
                &mut queued,
            );
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// One host/board trigger per effect for the complete set of linked cards.
    pub(super) fn enqueue_any_linked_observers(
        &mut self,
        members: Vec<LinkedCard>,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if members.is_empty() {
            return Ok(());
        }
        let mut queued = Vec::new();
        for owner in [self.game.turn, 1 - self.game.turn] {
            if !members.iter().any(|m| m.owner == owner) {
                continue;
            }
            let event = Event::Linked {
                members: members.clone(),
            };
            for inst in &self.game.players[owner].battle {
                self.scan_instance_for_when(
                    inst,
                    When::AnyLinked,
                    owner,
                    &event,
                    generation,
                    &mut queued,
                );
            }
        }
        self.queue_effects(queued)
    }

    /// N3 (BT17-090 Tomonori Ryusenji): the board-observer sweep for "[Your Turn] when an
    /// effect places a Tamer card in one of YOUR Digimon's digivolution cards". `Event::UnderPlaced`
    /// is subject-keyed to `host`, so `collect_responders` never reaches a SEPARATE observer instance
    /// (the watching Tamer) — this bespoke sweep does, mirroring
    /// [`Self::enqueue_opponent_digivolve_or_stack_add_observers`]. Scans the HOST OWNER's OWN battle
    /// instances (Top + Inherited + installed) for a [`When::TamerUnderPlaced`] effect, keyed to that
    /// observer with the owner as `controller`. `by` rides the `Event::UnderPlaced` payload so the
    /// observer's `run` can gate "by your effect". Out-of-range owner = no-op.
    pub(super) fn enqueue_tamer_under_placed_observers(
        &mut self,
        owner: Pid,
        event: &Event,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if owner >= self.game.players.len() {
            return Ok(());
        }
        // The same payload the primary event carried (its `tamer` is `true` here).
        let mut queued: Vec<PendingEffect> = Vec::new();
        for inst in &self.game.players[owner].battle {
            self.scan_instance_for_when(
                inst,
                When::TamerUnderPlaced,
                owner,
                event,
                generation,
                &mut queued,
            );
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// M2 (BT5-044 Sakuyamon): broadcast a breeding→battle move to the OTHER battle
    /// instances on BOTH sides for [`When::WhenDigimonMovesToBattle`]. [`Event::MovedToBattle`] is
    /// subject-keyed to the moved Digimon (the N1 self-trigger ST22-02/03 rely on — NOT broadcast),
    /// so `collect_responders` never reaches an observer; this bespoke sweep scans EVERY battle
    /// instance on EITHER side (Q1328: the opponent's Digimon-moving observer must fire during the
    /// §6-4 breeding phase), mirroring [`Self::enqueue_won_battle_observers`]. BOTH sides, because
    /// BT5-044 reacts to the OPPONENT's move ("[Opponent's Turn] when your opponent's Digimon
    /// moves"); the `run` scopes via the event's `owner`. The MOVED instance is SKIPPED (its own
    /// `[When Moving]` rode the `emit_trigger` self path — a second enqueue here would double-fire).
    /// Exact `When` match (not `responds_to`): a plain `WhenMoving` stays a self-trigger. Called from
    /// the single move choke (`Sim::move_breeding_to_battle`), right after the self emit.
    pub(super) fn enqueue_moved_observers(
        &mut self,
        moved: Iid,
        event: &Event,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        let mut queued: Vec<PendingEffect> = Vec::new();
        for p in 0..self.game.players.len() {
            for inst in &self.game.players[p].battle {
                if inst.iid == moved {
                    continue; // the moved Digimon rode the `emit_trigger` self path — never twice
                }
                self.scan_instance_for_when(
                    inst,
                    When::WhenDigimonMovesToBattle,
                    p,
                    event,
                    generation,
                    &mut queued,
                );
            }
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// M4 (ST14) + V5 (ST18-14): a Digimon `attacker` declared an attack at `target` (§11-2-7).
    /// Fires the attacker's own `When::WhenAttacking` (self-trigger, via the standard responder
    /// sweep) AND two BROADCASTs off the one `Event::Attacking` (the single attack-declaration emit
    /// point, §11-2): the OPPONENT's field reacts via M4 `When::WhenOpponentAttacks` (ST14-09
    /// BeelStarmon), and the ATTACKER's OWN field reacts via V5 `When::WhenYouAttack` (ST18-14 Shoto
    /// Kazama "[Your Turn] when any of your Digimon attack your opponent's Digimon …"). Each side's
    /// `When` is dispatched only to that side, so the `run` already knows whose Digimon attacked.
    pub(super) fn emit_attacking(
        &mut self,
        attacker: Iid,
        target: AttackTarget,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        let event = Event::Attacking {
            iid: attacker,
            target,

            facts: self.capture_card_at_event(attacker)?,
        };
        // M11 (BT10-042 Venusmon): "this Digimon can't activate its [When Attacking]
        // effects" — skip the attacker's own self-trigger enqueue only (the mirror of
        // `emit_digivolved`'s `WhenDigivolvingEffects` gate). `Event::Attacking`'s subject is the
        // attacker, so `emit_trigger` reaches exactly its own `When::WhenAttacking` effects. The
        // `WhenYouAttack` / `WhenOpponentAttacks` broadcasts below still fire (Q1970: they are not
        // the restricted Digimon's own `[When Attacking]` effects).
        if !self
            .read_query(|reader| reader.restricted(attacker, Restriction::WhenAttackingEffects))?
        {
            self.emit_trigger(event.clone(), generation)?;
        }
        self.queue_attack_keywords(attacker, &event, generation)?;
        let Some((owner, _)) = self.find_instance(attacker) else {
            return Ok(()); // attacker not on the field (degenerate) → no broadcast
        };
        let mut queued: Vec<PendingEffect> = Vec::new();
        for p in 0..self.game.players.len() {
            // V5: the attacking side reacts via `WhenYouAttack`; the defending side via the M4
            // `WhenOpponentAttacks`. (The attacker's own `[When Attacking]` self-trigger is the
            // separate `emit_trigger` above; a Digimon reacting to its own attack via `WhenYouAttack`
            // is harmless — no card declares both.)
            let want = if p == owner {
                When::WhenYouAttack
            } else {
                When::WhenOpponentAttacks
            };
            for inst in &self.game.players[p].battle {
                self.scan_instance_for_when(inst, want, p, &event, generation, &mut queued);
                // NEW-5 (EX12-028): the any-side union — "[All Turns] when a Digimon
                // attacks" fires for EITHER player's declaration under ONE OPT key (the
                // `AnyPlayedOrAnyDigivolved` exact-`When` sweep discipline).
                self.scan_instance_for_when(
                    inst,
                    When::WhenAnyDigimonAttacks,
                    p,
                    &event,
                    generation,
                    &mut queued,
                );
            }
        }
        // (EX9-057 Abbadomon Core): the DEFENDER's BREEDING area reacts to the declaration
        // too. `collect_responders` reaches `ActiveAt::Breeding` boxes via
        // `collect_breeding_responders`, but this bespoke sweep walked only the battle area, so a
        // `{Breeding}[Opponent's Turn] When one of your opponent's Digimon attacks …` box was never
        // asked. Appended at the tail, mirroring where the breeding responders sit in
        // `collect_responders`' order. Direction is explicit: only the NON-attacking side, because
        // the wording is "when one of your OPPONENT's Digimon attacks" (the attacker's own breeding
        // area must never be offered the window).
        for p in 0..self.game.players.len() {
            if p == owner {
                continue;
            }
            for inst in &self.game.players[p].breeding {
                self.scan_breeding_instance_for_when(
                    inst,
                    When::WhenOpponentAttacks,
                    p,
                    &event,
                    generation,
                    &mut queued,
                );
            }
        }
        self.queue_effects(queued)?;
        for p in 0..self.game.players.len() {
            let when = if p == owner {
                When::WhenYouAttack
            } else {
                When::WhenOpponentAttacks
            };
            self.enqueue_security_triggers(p, &event, when, generation)?;
            self.enqueue_security_triggers(p, &event, When::WhenAnyDigimonAttacks, generation)?;
        }

        Ok(())
    }

    /// Face-up security effects share ordinary pending order and source tracking.
    pub(super) fn enqueue_security_triggers(
        &mut self,
        owner: Pid,
        event: &Event,
        when: When,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        let mut queued = Vec::new();
        for (ix, slot) in self.game.players[owner].security.iter().enumerate().rev() {
            if !slot.faceup {
                continue;
            }
            let Some(def) = self.registry.get(&slot.card) else {
                continue;
            };
            for (effect_idx, eff) in def.effects.iter().enumerate() {
                if eff.when != when || eff.active_at != ActiveAt::Security {
                    continue;
                }
                queued.push(PendingEffect {
                    display_grant: None,
                    processing: None,
                    prior_position: None,
                    origin: Some(EffectOrigin::Card(slot.card.identity)),
                    sequence: 0,
                    iid: None,
                    source: slot.card.number().clone(),
                    effect_idx,
                    controller: owner,
                    event: event.clone(),
                    generation,
                    owned_scan: false,
                    added_timing: None,
                    granter: None,
                    granted_source: None,
                    anchor: Some(ZoneAnchor::Security { owner, ix }),
                    kind: PendingKind::Effect,
                });
            }
        }
        self.queue_effects(queued)?;

        Ok(())
    }

    /// Preserve completed digivolution facts and enqueue effects permitted in its field zone.
    #[allow(clippy::too_many_arguments)] // The chosen line's reading rides with the completion.
    pub(super) fn emit_digivolved(
        &mut self,
        iid: Iid,
        dna: bool,
        from_trash: bool,
        by_effect: bool,
        levels: Option<crate::state::DigivolutionLevels>,
        // Whether the line §8-1-2-1 chose reads the source as a Digimon. Only the EFFECT box's
        // 「として扱い」 row does; a printed from-a-Tamer row does not (Q2913), and four ＜Hybrid＞
        // cards print BOTH, so the destination card cannot answer this on its own.
        line_reads_source_as_digimon: bool,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        self.game.digivolved_this_turn = true;
        // M8: `from_trash` rides the event so a `[When Digivolving]` box can branch on
        // "… OR is digivolving from the trash" (BT9-075/078/081).
        let Some((owner, zone, ix)) = self.find_field_instance(iid) else {
            return Ok(());
        };
        let (source_is_tamer, source_read_as_digimon) = {
            let stack = match zone {
                FieldZone::Battle => &self.game.players[owner].battle[ix].stack,
                FieldZone::Breeding => &self.game.players[owner].breeding[ix].stack,
            };
            let source_is_tamer = stack
                .len()
                .checked_sub(2)
                .and_then(|src_ix| stack.get(src_ix))
                .and_then(StackCard::face_up)
                .and_then(|c| self.registry.get(c))
                .is_some_and(|d| d.card_type == CardType::Tamer);
            (
                source_is_tamer,
                !source_is_tamer || line_reads_source_as_digimon,
            )
        };
        let event = Event::Digivolved {
            iid,
            dna,
            from_trash,
            by_effect,
            levels,

            source_was_digimon: source_read_as_digimon,
        };
        match zone {
            FieldZone::Battle => {
                *self
                    .game
                    .field_state_mut(owner, FieldZone::Battle, ix)
                    .digivolved_by_effect = by_effect
            }
            FieldZone::Breeding => {
                *self
                    .game
                    .field_state_mut(owner, FieldZone::Breeding, ix)
                    .digivolved_by_effect = by_effect
            }
        }
        // N7 (ST22-04): "this Digimon can't activate its [When Digivolving] effects" — skip
        // the SELF-trigger enqueue only. `Event::Digivolved`'s subject is the digivolving
        // instance, so this `emit_trigger` reaches exactly its own `When::WhenDigivolving`
        // effects (printed + inherited + installed). The `WhenYouDigivolve` broadcast below
        // still fires: other cards' "when one of your Digimon digivolves" effects are not the
        // restricted Digimon's own [When Digivolving] effects.
        if !self.read_query(|reader| reader.restricted(iid, Restriction::WhenDigivolvingEffects))? {
            self.emit_trigger(event.clone(), generation)?;
        }

        // §3-4-7: only explicitly breeding-scoped effects observe this digivolution.
        if zone == FieldZone::Breeding {
            return Ok(());
        }

        // F2 (Q6693/Q6694): a Digimon digivolving FROM a Tamer via a CS printed/effect
        // digivolve line does NOT trigger board "when a Digimon digivolves" / "when one of your
        // Digimon digivolves" OBSERVERS (e.g. 093 Ami Aiba). The digivolving card's OWN `[When
        // Digivolving]` (the self-trigger above) and the §8-1-3 bonus draw (paid at the digivolve
        // site, not here) DO still happen (Eater Eve/Adam fire their own boxes on the cheap Tamer
        // route). The immediate source is the card just BELOW the new top (§4-7: the digivolved card
        // stacked ON TOP of the former top = the source's identity).
        //
        // EXCLUSION — the EFFECT-box 「として扱い」 row (§8-1 "treat the Tamer as a level-N
        // Digimon"): there the Tamer IS a Digimon digivolving, so every board observer fires
        // normally (BT7-081 Bokomon, Q1159). The REQUIREMENT box's own from-a-Tamer row is not
        // that: **Q2913** — "it digivolves from the Tamer as-is. It isn't treated as a Digimon
        // that digivolves, therefore 'when a Digimon would digivolve' effects and 'when a Digimon
        // digivolves' effects don't trigger."
        //
        // What that removes is the boxes worded about a DIGIMON digivolving — not the sweep. The
        // Tamer DID digivolve, so §15-4-2 still reaches a box whose printed subject names a Tamer
        // (`When::digivolution_subject`). The same is true of the Q6693 CS Tamer-source
        // route above, which is why one gate covers both.

        {
            let mut queued: Vec<PendingEffect> = Vec::new();
            for inst in &self.game.players[owner].battle {
                // M4: `scan_instance_for_when` uses `responds_to`, so `WhenPlayedOrYouDigivolve` is
                // picked up here too — the digivolve half of that dual-event trigger (its play half
                // rides the `Event::AnyPlayed` broadcast through `collect_responders`).
                self.scan_instance_for_when(
                    inst,
                    When::WhenYouDigivolve,
                    owner,
                    &event,
                    generation,
                    &mut queued,
                );
            }
            retain_digivolution_subject(
                &mut queued,
                self.registry,
                source_is_tamer,
                source_read_as_digimon,
            );
            self.queue_effects(queued)?;
            // M4 (BT11-088 Bagramon): the "when an OPPONENT's Digimon digivolves" half — the
            // opponent-of-`owner`'s board observes this digivolve. Fired off the same single choke as the
            // self / `WhenYouDigivolve` sweeps (the broadcast carrier is subject-keyed, so the observer
            // can only reach it via this bespoke sweep). DNA / burst / blast / from-trash all route
            // through `emit_digivolved`, so every digivolve is observed once.
            self.enqueue_opponent_digivolve_or_stack_add_observers(
                iid,
                owner,
                generation,
                source_read_as_digimon,
                source_is_tamer,
            )?;
            // A4 (BT25-028/077/058): the DIGIVOLVE half of the two any-player combined
            // boxes — a BOTH-boards sweep ("when ANY Digimon … digivolve", so either side observes
            // either side's digivolve), carrying the same `Event::Digivolved`. Exact-`When` scans
            // (each combined box's `responds_to` widens only its OWN dispatch wants), so a plain
            // `WhenYouDigivolve` / `WhenOpponentDigivolvesOrStackAdded` box never double-fires
            // here. Inside the Q6693 gate: these are board digivolve observers, suppressed for a
            // CS Tamer-source digivolve like the two sweeps above. The digivolving instance is NOT
            // skipped ("any Digimon" covers it; its own `[When Digivolving]` is the distinct
            // subject-keyed `emit_trigger` above, so no double-fire).
            let mut queued: Vec<PendingEffect> = Vec::new();
            for p in 0..self.game.players.len() {
                for inst in &self.game.players[p].battle {
                    self.scan_instance_for_when(
                        inst,
                        When::AnyPlayedOrAnyDigivolved,
                        p,
                        &event,
                        generation,
                        &mut queued,
                    );
                    // NEW-1 (AD1-001/010): the triple-union combined box (Digimon/Tamer
                    // plays + any digivolve) — its digivolve half rides this same both-boards
                    // sweep via its own exact-`When` scan.
                    self.scan_instance_for_when(
                        inst,
                        When::AnyCardPlayedOrAnyDigivolved,
                        p,
                        &event,
                        generation,
                        &mut queued,
                    );
                    // BT25-058 Callismon: the by-effect combined box — dispatch-gated on the A4
                    // provenance so a player digivolve neither fires it nor burns its OPT key.
                    if by_effect {
                        self.scan_instance_for_when(
                            inst,
                            When::DigimonPlayedOrDigivolvedByEffect,
                            p,
                            &event,
                            generation,
                            &mut queued,
                        );
                    }
                }
            }
            retain_digivolution_subject(
                &mut queued,
                self.registry,
                source_is_tamer,
                source_read_as_digimon,
            );
            self.queue_effects(queued)?;
        }

        Ok(())
    }

    // ── : the pending-effect picker (§15-4-3) ──

    /// The §15-4-3 picker's per-row mark: why resolving THIS row accomplishes nothing, or `None`.
    /// One dry-run decides both answers, so a row costs what viability probe already
    /// cost it — except a "by X, Y" row, which pays for one more (see below). `pos` is the row's
    /// index in [`Game::pending`], the deep probe's dequeue key.
    pub(super) fn probe_row_no_effect(
        &self,
        pos: usize,
        pe: &PendingEffect,
        chooser: Pid,
    ) -> Option<NoEffectReason> {
        let verdict = EffectProbe::row(self, chooser).pending(pe);
        match verdict {
            ProbeVerdict::Dead => Some(NoEffectReason::ResolvesToNothing),
            ProbeVerdict::Live | ProbeVerdict::Unknown => None,
            ProbeVerdict::LivePaid => self
                .probe_paid_for_nothing(pos, pe, chooser)
                .then_some(NoEffectReason::PaidForNothing),
        }
    }

    /// §15-7-5: whether clicking this row would pay X in full and buy nothing. The shallow probe
    /// above cannot answer it — the cost has to actually run — so this one resolves the pending on
    /// a THROWAWAY board along the path a click takes (gate pre-answered yes,
    /// [`Self::run_effect_gated`]) and reads the note the resolution files. Reached only for a run
    /// whose first batch IS a cost, so no ordinary row pays for the board clone. `pos` is the
    /// row's index in [`Game::pending`].
    fn probe_paid_for_nothing(&self, pos: usize, pe: &PendingEffect, chooser: Pid) -> bool {
        // The probe applies ops the player never chose; its records must not become coverage.
        #[cfg(test)]
        let _quiet = crate::trace::suppress();
        let mut draft = self.game.clone();
        // Mirror the click path (`Sim::settle`): the row must leave the queue before it runs, or a
        // settle reached inside the run (an attack, a rider) drains it a second time and the second
        // resolution's note is read as this one's. An out-of-range row is a no-op, never a panic.
        if pos >= draft.pending.len() {
            return false;
        }
        draft.pending.remove(pos);
        let mut probe = Sim::new(&mut draft, self.registry, &[]);
        let mut run = ProbeRun::new(chooser, 0);
        run.deep = true;
        probe.probe = Some(run);
        let scope = RunScope::default();
        probe.begin_run(&scope);
        let root = scope.read_root.get();
        let _ = probe.run_effect_inner(
            pe,
            Some(true),
            false,
            scope,
            DecisionScope::default(),
            None,
            None,
        );
        if probe.probe.as_ref().is_some_and(|p| p.ordering_stop) {
            return false;
        }
        // Child responders have their own execution roots, even on the same card.
        probe.notes.iter().any(|n| {
            n.kind == NoteKind::PaidForNothing && n.origin.is_some_and(|(run, _)| Some(run) == root)
        })
    }

    /// §15-14-5-1: cancel the now-ineligible security effects at the shuffle boundary.
    pub(super) fn prune_face_down_security_pending(&mut self, player: Pid) {
        let reader = Reader::on(self.board(self.game.turn), self.registry);
        let keep: Vec<_> = self
            .game
            .pending
            .iter()
            .map(|pe| {
                !matches!(pe.anchor, Some(ZoneAnchor::Security { owner, .. }) if owner == player)
                    || reader.pending_security_available(pe)
            })
            .collect();
        let mut keep = keep.into_iter();
        self.game.pending.retain(|_| keep.next().unwrap_or(true));
    }

    pub(super) fn prune_lost_keyword_pending(&mut self) -> Result<(), NeedDecision> {
        if !self
            .game
            .pending
            .iter()
            .any(|pe| pe.kind.clone().keyword_copy().is_some())
        {
            return Ok(());
        }
        let keep: Vec<bool> = self.read_query(|reader| {
            reader
                .game
                .pending
                .iter()
                .map(|pe| {
                    pe.kind.clone().keyword_copy().is_none()
                        || pe
                            .iid
                            .is_some_and(|iid| reader.has_pending_keyword(iid, pe.kind.clone()))
                })
                .collect()
        })?;
        let mut keep = keep.into_iter();
        self.game.pending.retain(|_| keep.next().unwrap_or(true));
        Ok(())
    }

    /// Drop every queued pending that would be silently skipped when reached: §15-4-4
    /// invalidated (its subject instance left the field — iids are never reused, so
    /// invalid stays invalid), unresolvable (unknown card/idx), or already at its §15-14-1
    /// use cap (uses only grow within a drain). All three predicates are MONOTONE within
    /// one settle drain, so pruning eagerly — before the picker counts its options — is
    /// observably identical to the old lazy drop-on-reach, and keeps dead entries out of
    /// the player's picker.
    pub(super) fn prune_dead_pending(&mut self) -> Result<(), NeedDecision> {
        let keep: Vec<bool> = self.read_query(|reader| {
            reader
                .game
                .pending
                .iter()
                .map(|pe| {
                    // Q882: memory processing is independent of its departed source.
                    if matches!(
                        pe.processing,
                        Some(crate::state::PendingProcessing::Memory(_))
                    ) {
                        return true;
                    }
                    if pe
                        .iid
                        .is_some_and(|id| reader.find_field_instance(id).is_none())
                    {
                        return false;
                    }
                    // (§15-4-4 / Q6819): the pending's card left the zone it occupied at
                    // enqueue time — the zone exit crossed the anchor out. Dead stays dead
                    // (§3-1-3-1: a card re-entering a zone is a NEW card), so the §15-4-3 picker
                    // never lists it.
                    if pe.anchor == Some(ZoneAnchor::Departed) {
                        return false;
                    }
                    // An `Under` anchor's slot survives only while its HOST stands on the field —
                    // the host leaving takes the whole pile with it, and those pile drains happen
                    // on the detached instance where the exit choke cannot see them. Defensive: no
                    // production enqueue writes an `Under` anchor today.
                    if let Some(ZoneAnchor::Under { host, .. }) = pe.anchor
                        && reader.find_field_instance(host).is_none()
                    {
                        return false;
                    }
                    // Round 2: a keyword pending has no `effects` box, no ownership
                    // and no §15-14-1 cap — it lives exactly as long as its anchored slot
                    // (checked above; the enqueue never writes `anchor: None` for these).
                    if let PendingKind::Piercing { attack_id } = pe.kind {
                        return reader.piercing_pending_is_live(pe, attack_id);
                    }
                    if pe.kind.clone().keyword_copy().is_some() {
                        return pe
                            .iid
                            .is_some_and(|iid| reader.has_pending_keyword(iid, pe.kind.clone()));
                    }
                    if pe.kind != PendingKind::Effect {
                        return true;
                    }
                    match reader
                        .registry
                        .get(&pe.source)
                        .and_then(|d| d.effects.get(pe.effect_idx))
                    {
                        Some(eff) => {
                            // Remove inactive sources before offering the ordering menu.
                            if !reader.pending_still_owned(pe, eff) {
                                return false;
                            }
                            !reader.at_cap(&pe.source, pe.effect_idx, eff, pe.origin.clone())
                        }
                        None => false,
                    }
                })
                .collect()
        })?;
        if keep.iter().all(|k| *k) {
            return Ok(());
        }
        let mut it = keep.iter();
        self.game.pending.retain(|_| *it.next().unwrap_or(&true));
        Ok(())
    }

    /// The §15-4-3 batch now up for resolution: queue positions of every pending at the
    /// max generation belonging to the batch's chooser (§15-4-5 derived triggers first;
    /// the turn player when they have any at that generation, else the non-turn player).
    /// The batch head (`positions[0]`) is the default-order pick — FIFO by insertion
    /// position, exactly what the legacy `select_next` resolved. `None` when the
    /// queue is empty.
    pub(super) fn pending_batch(&self, after: Option<u64>) -> Option<(u32, Pid, Vec<usize>)> {
        let eligible = || {
            self.game
                .pending
                .iter()
                .filter(|p| after.is_none_or(|base| p.sequence > base))
        };
        let max_gen = eligible().map(|p| p.generation).max()?;
        let turn = self.game.turn;
        let chooser = if eligible().any(|p| p.generation == max_gen && p.controller == turn) {
            turn
        } else {
            eligible()
                .find(|p| p.generation == max_gen)
                .map(|p| p.controller)?
        };
        let positions = self
            .game
            .pending
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                after.is_none_or(|base| p.sequence > base)
                    && p.generation == max_gen
                    && p.controller == chooser
            })
            .map(|(i, _)| i)
            .collect();
        Some((max_gen, chooser, positions))
    }

    /// The FACE the picker shows for one queued pending: the acting instance's current top
    /// card, or the pending's own card off-field (and always the deleted card itself for a §16
    /// keyword pending). NOT [`Sim::run_effect`]'s naming for an `[On Deletion]` box, which
    /// reads the deleted top card off the event and names the printed card only as
    /// `inherited_from`. Deliberate: this face is also the picker's RAISE key (see the ident
    /// fold in `drain_pending`), where two link boxes on one deleted host must stay distinct.
    ///
    /// Split out of [`Self::pending_effect_view`] so the picker's distinguishability test can
    /// be taken WITHOUT building the views — building one now costs a handler dry-run
    /// and most drain iterations raise no picker at all.
    pub(super) fn pending_display_card(&self, pe: &PendingEffect) -> CardId {
        match pe.kind {
            PendingKind::Effect
            | PendingKind::Vortex { .. }
            | PendingKind::Overclock { .. }
            | PendingKind::Execute { .. }
            | PendingKind::Engage { .. }
            | PendingKind::Alliance { .. }
            | PendingKind::Raid { .. } => {
                (pe.iid.and_then(|iid| self.top_face(iid))).unwrap_or_else(|| pe.source.clone())
            }
            _ => pe.source.clone(),
        }
    }

    /// The display view of one queued pending: the face from [`Self::pending_display_card`],
    /// `inherited_from` when the box is printed on a card other than the acting Digimon's own,
    /// `granted` for an installed box.
    pub(super) fn pending_effect_view(&self, pe: &PendingEffect) -> PendingEffectView {
        if let Some(processing) = &pe.processing {
            return self.pending_processing_view(pe, processing);
        }

        // Round 2: a keyword pending's face is the deleted card + the keyword's FE
        // identifier ("Fortitude"/"Ascension" — the `play.kw.*` strings `ModifierView`
        // localizes by, same convention as `ReactionLabel::Keyword`). No timing chip: the
        // keyword tag is the label.
        let copy_position = if matches!(pe.event, Event::Deleted { .. })
            && let Some(ZoneAnchor::Trash { ix, .. }) = pe.anchor
        {
            let carrier = Self::position_label(["Trash", "トラッシュ", "廢卡區", "废弃区"], ix);
            Some(match &pe.prior_position {
                Some(source) => PromptText::owned(
                    format!(
                        "Deleted card: {} (before deletion: {})",
                        carrier.en, source.en
                    ),
                    format!("消滅したカード：{}（消滅前：{}）", carrier.ja, source.ja),
                    format!(
                        "消滅卡片：{}（消滅前：{}）",
                        carrier.zh_hant, source.zh_hant
                    ),
                    format!(
                        "消灭卡牌：{}（消灭前：{}）",
                        carrier.zh_hans, source.zh_hans
                    ),
                ),
                None => carrier,
            })
        } else {
            self.effect_copy_position(pe.origin.clone(), pe.iid)
        };
        let keyword = match pe.kind {
            PendingKind::Effect | PendingKind::Processing => None,
            PendingKind::Fortitude => Some("Fortitude"),
            PendingKind::Ascension => Some("Ascension"),
            PendingKind::Piercing { .. } => Some("Piercing"),
            PendingKind::Retaliation { .. } => Some("Retaliation"),
            PendingKind::Alliance { .. } => Some("Alliance"),
            PendingKind::Raid { .. } => Some("Raid"),
            PendingKind::Vortex { .. } => Some("Vortex"),
            PendingKind::Overclock { .. } => Some("Overclock"),
            PendingKind::Execute { .. } => Some("Execute"),
            PendingKind::Engage { .. } => Some("Engage"),
        };
        if let Some(kw) = keyword {
            let location = pe.kind.clone().keyword_location();
            let inherited = matches!(
                location,
                Some(ActiveAt::Inherited | ActiveAt::Breeding | ActiveAt::Link)
            ) || (location == Some(ActiveAt::Granted) && pe.origin.is_some());
            return PendingEffectView {
                processing_label: None,
                effect_ref: None,
                card: self.pending_display_card(pe),
                copy_position,
                iid: pe.iid,
                timing: None,
                inherited_from: inherited.then(|| pe.source.clone()),
                link: location == Some(ActiveAt::Link),
                granted: location == Some(ActiveAt::Granted),
                granter: pe.granter,
                keyword: Some(kw.to_string()),
            };
        }
        let eff = self.resolve(&pe.source, pe.effect_idx);
        let granted = pe.granter.is_some()
            || eff.is_some_and(|e| e.active_at == ActiveAt::Granted)
            || matches!(pe.origin, Some(EffectOrigin::Absorbed { .. }));
        // The source role survives leaving the field and equal-numbered top cards.
        let elsewhere = granted
            || eff.is_some_and(|e| {
                matches!(
                    e.active_at,
                    ActiveAt::Inherited | ActiveAt::Breeding | ActiveAt::Link | ActiveAt::Granted
                )
            });
        let actor = eff
            .map(|effect| self.pending_actor(pe, effect).0)
            .and_then(|actor| actor.card)
            .unwrap_or_else(|| self.pending_display_card(pe));
        PendingEffectView {
            processing_label: None,
            effect_ref: self
                .registry
                .get(&pe.source)
                .and_then(|card| card.effect_ref(pe.effect_idx)),
            card: actor,
            copy_position,
            iid: pe.iid,
            timing: eff.and_then(|e| {
                EffectTiming::from_when(EffectTiming::trigger_when(e.when, &pe.event))
            }),
            inherited_from: elsewhere.then(|| pe.source.clone()),
            link: eff.is_some_and(|e| e.active_at == ActiveAt::Link),
            granted,
            granter: pe.granter,
            keyword: None,
        }
    }

    fn position_label(names: [&str; 4], index: usize) -> PromptText {
        let n = index.saturating_add(1);
        PromptText::owned(
            format!("{} {n}", names[0]),
            format!("{} {n}", names[1]),
            format!("{} {n}", names[2]),
            format!("{} {n}", names[3]),
        )
    }

    fn stack_copy_position(
        stack: &[StackCard],
        origin: Option<EffectOrigin>,
    ) -> Option<PromptText> {
        let (reference, absorber) = match origin? {
            EffectOrigin::Card(reference) => (reference, None),
            EffectOrigin::Absorbed {
                donor, absorber, ..
            } => (donor, Some(absorber)),
            _ => return None,
        };
        if let Some(index) = stack
            .iter()
            .position(|c| c.card.identity == reference && !c.face_down)
        {
            if index + 1 >= stack.len() {
                return None;
            }
            let source =
                Self::position_label(["Digivolution card", "進化元", "進化元", "进化源"], index);
            let Some(absorber) = absorber else {
                return Some(source);
            };
            let via_index = stack
                .iter()
                .position(|c| c.card.identity == absorber && !c.face_down)?;
            let via = if via_index + 1 == stack.len() {
                crate::decision::prompt::catalog::engine_sim_triggers::TOP_CARD
                    .text()
                    .clone()
            } else {
                Self::position_label(
                    ["digivolution card", "進化元", "進化元", "进化源"],
                    via_index,
                )
            };
            return Some(PromptText::owned(
                format!("{} (gained via {})", source.en, via.en),
                format!("{}（{}から獲得）", source.ja, via.ja),
                format!("{}（由{}取得）", source.zh_hant, via.zh_hant),
                format!("{}（由{}获得）", source.zh_hans, via.zh_hans),
            ));
        }
        None
    }

    /// Locate the selected printed copy using its rules identity; only disclose visible positions.
    pub(super) fn effect_copy_position(
        &self,
        origin: Option<EffectOrigin>,
        iid: Option<Iid>,
    ) -> Option<PromptText> {
        let reference = match origin.clone()? {
            EffectOrigin::Card(reference)
            | EffectOrigin::Absorbed {
                donor: reference, ..
            } => reference,
            _ => return None,
        };
        if let Some(inst) = iid.and_then(|iid| {
            self.game
                .players
                .iter()
                .flat_map(|p| p.battle.iter().chain(&p.breeding))
                .find(|inst| inst.iid == iid)
        }) {
            if let Some(position) = Self::stack_copy_position(&inst.stack, origin) {
                return Some(position);
            }
            if let Some(index) = inst.links.iter().position(|c| c.identity == reference) {
                return Some(Self::position_label(
                    ["Link card", "リンクカード", "連線卡", "链接卡"],
                    index,
                ));
            }
        }
        for player in &self.game.players {
            if let Some(index) = player.hand.iter().position(|c| c.identity == reference) {
                return Some(Self::position_label(
                    ["Hand", "手札", "手牌", "手牌"],
                    index,
                ));
            }
            if let Some(index) = player.trash.iter().position(|c| c.identity == reference) {
                return Some(Self::position_label(
                    ["Trash", "トラッシュ", "廢卡區", "废弃区"],
                    index,
                ));
            }
            if let Some(index) = player
                .security
                .iter()
                .position(|c| c.faceup && c.card.identity == reference)
            {
                return Some(Self::position_label(
                    ["Security", "セキュリティ", "安全區", "安防区"],
                    index,
                ));
            }
        }
        None
    }

    pub(super) fn effect_granter(&self, origin: Option<EffectOrigin>) -> Option<Pid> {
        match origin? {
            EffectOrigin::Granted { host, id } => self
                .game
                .players
                .iter()
                .flat_map(|p| p.battle.iter().chain(&p.breeding))
                .find(|inst| inst.iid == host)
                .and_then(|inst| inst.installed.iter().find(|grant| grant.id == id))
                .and_then(|grant| grant.granter)
                .or_else(|| {
                    self.game
                        .timed_auras
                        .iter()
                        .find(|aura| aura.id == id)
                        .map(|aura| aura.controller)
                }),
            EffectOrigin::BoardGrant { donor, .. } => self.game.players.iter().position(|p| {
                p.battle
                    .iter()
                    .chain(&p.breeding)
                    .any(|inst| inst.stack.iter().any(|card| card.card.identity == donor))
            }),
            EffectOrigin::Card(_) | EffectOrigin::Absorbed { .. } => None,
        }
    }

    /// Ask `chooser` which of the simultaneously-pending effects resolves next.
    /// Returns `k < options.len()` (resolve option `k`, gate pre-answered yes),
    /// `k == len` (default order, ask each gate — the bot's standing answer), or
    /// `k == len + 1` (skip all gated optionals). Mirrors the `ask_*` replay machinery:
    /// an in-range recorded `Number` is consumed, anything else re-raises.
    /// `reasons` parallels `options`: the per-row "resolving this processes nothing" mark and
    /// why ([`Self::probe_row_no_effect`]) — viability answer, or the §15-7-5 one for
    /// a row that would pay its cost and buy nothing.
    pub(super) fn ask_pending_effect(
        &mut self,
        chooser: Pid,
        options: Vec<PendingEffectView>,
        reasons: &[Option<NoEffectReason>],
        skip: PendingSkip,
    ) -> Result<usize, NeedDecision> {
        let n = options.len() + 1 + usize::from(skip.can_skip);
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
        let mut prompt = DecisionPrompt::system_with_label(
            PickIntent::Choose,
            PENDING_PICKER_PROMPT.text().clone(),
        );
        prompt.pending_skip = Some(skip);
        prompt.warnings = options
            .iter()
            .enumerate()
            .filter_map(|(i, v)| {
                Some(ChoiceWarning {
                    blocked: None,
                    source_zone: None,
                    option: Some(i),
                    kind: WarningKind::NoEffect(reasons.get(i).copied().flatten()?),
                    card: Some(v.card.clone()),
                })
            })
            .collect();
        Err(NeedDecision::new(Decision {
            chooser,
            kind: DecisionKind::ChoosePendingEffect { options },
            prompt,
        }))
    }
}

/// The picker's engine-system header (4 languages, like every prompt).
///
/// Round 7 (user ruling 甲, 2026-08-25): the CJK em-dash 「——」 is out of THIS window — it
/// reads as the character 一. The zh strings join their two clauses with a comma instead (the
/// dash was doing plain "situation, then instruction" work, which 「，」 carries natively and
/// without a second sentence-final 。 in a one-line prompt). `en` keeps its em-dash — normal
/// Latin typography, and the ruling is about the CJK glyph — and `ja` already breaks with 。
/// The rest of the engine's ~180 dashed prompts are scope, not this spec's.
use crate::decision::prompt::catalog::engine_sim_triggers::PENDING_PICKER_PROMPT;

/// Printed boxes fold identical triggers; each scheduled processing keeps its own identity.
pub(super) type PendingKey = (Option<Iid>, CardId, u64, PendingKind, Option<EffectOrigin>);

/// [`PendingKey`] for one queued pending.
pub(super) fn pending_key(pe: &PendingEffect, registry: &Registry) -> PendingKey {
    let index = if pe.kind == PendingKind::Processing {
        pe.sequence
    } else if pe.kind == PendingKind::Effect {
        registry
            .get(&pe.source)
            .and_then(|card| {
                card.effect_texts
                    .iter()
                    .find(|text| text.registrations.contains(&pe.effect_idx))
            })
            .and_then(|text| text.registrations.iter().min().copied())
            .unwrap_or(pe.effect_idx) as u64
    } else {
        pe.effect_idx as u64
    };
    (
        pe.iid,
        pe.source.clone(),
        index,
        pe.kind.clone(),
        pe.origin.clone(),
    )
}

impl Reader<'_> {
    pub(super) fn collect_responders(&self, event: &Event, category: Category) -> Vec<Responder> {
        if matches!(event, Event::CardsPlaced { .. }) {
            let mut seen = Vec::new();
            return event
                .placement_timings()
                .into_iter()
                .flat_map(|(timing, subject)| {
                    self.collect_timing_responders(timing, subject, category)
                })
                .filter(|r| {
                    let key = (r.iid, r.source.clone(), r.effect_idx, r.origin.clone());
                    if seen.contains(&key) {
                        false
                    } else {
                        seen.push(key);
                        true
                    }
                })
                .collect();
        }
        if matches!(event, Event::CardsPlayed { .. }) {
            let mut seen = Vec::new();
            return event
                .play_timings()
                .flat_map(|timing| self.collect_timing_responders(timing, None, category))
                .filter(|r| {
                    let key = (r.iid, r.source.clone(), r.effect_idx, r.origin.clone());
                    if seen.contains(&key) {
                        false
                    } else {
                        seen.push(key);
                        true
                    }
                })
                .collect();
        }
        let mut responders =
            self.collect_timing_responders(event.matches(), event.subject(), category);
        if let Event::OptionTrashedFromBattle { members } = event {
            // The trash-side box says "this card", so an older copy cannot respond.
            responders.retain(|r| {
                r.iid.is_some()
                    || members.iter().any(|member| {
                        member
                            .arrival
                            .is_some_and(|id| r.origin == Some(EffectOrigin::Card(id)))
                    })
            });
        }
        responders
    }
    pub(super) fn collect_timing_responders(
        &self,
        when: When,
        subject: Option<Iid>,
        category: Category,
    ) -> Vec<Responder> {
        let mut out = Vec::new();
        if subject.is_some_and(|iid| {
            matches!(
                crate::state::find_field_instance(self.game, iid),
                Some((_, FieldZone::Breeding, _))
            )
        }) {
            self.collect_breeding_responders(category, when, &mut out);
            out.retain(|responder| responder.iid == subject);
            return out;
        }
        self.collect_field_responders(when, category, subject, &mut out);
        if subject.is_none() {
            self.collect_breeding_responders(category, when, &mut out);
        }
        // A trash source observes public events independently of the field subject.
        if category == Category::Trigger {
            self.collect_trash_responders(when, &mut out);
        }
        out
    }
    /// Trash boxes keep their physical copy as the pending source (§15-4-4 / Q6819).
    pub(super) fn collect_trash_responders(&self, when: When, out: &mut Vec<Responder>) {
        for p in 0..self.game.players.len() {
            for (ix, card) in self.game.players[p].trash.iter().enumerate() {
                let Some(def) = self.registry.get(card) else {
                    continue;
                };
                for (idx, eff) in def.effects.iter().enumerate() {
                    if eff.active_at == ActiveAt::Trash
                        && crate::state::turn_scope_active(self.game.turn, p, eff.turn)
                        && eff.when.responds_to(when)
                        && eff.when.category() == Category::Trigger
                    {
                        out.push(Responder {
                            display_grant: None,
                            origin: Some(EffectOrigin::Card(card.identity)),
                            iid: None,
                            source: card.number().clone(),
                            effect_idx: idx,
                            controller: p,
                            owned: false,
                            granter: None,
                            granted_source: None,
                            // THIS copy's trash slot — leaving it kills the
                            // pending (§15-4-4 / Q6819); a same-number copy elsewhere in
                            // the trash never answers for it (ADR 0009).
                            anchor: Some(ZoneAnchor::Trash { owner: p, ix }),
                        });
                    }
                }
            }
        }
    }
    /// Breeding effects retain the printed/inherited stack-position distinction.
    pub(super) fn collect_breeding_responders(
        &self,
        category: Category,
        when: When,
        out: &mut Vec<Responder>,
    ) {
        for p in 0..self.game.players.len() {
            for inst in &self.game.players[p].breeding {
                let top = inst.stack.len().saturating_sub(1);
                for (i, card) in inst
                    .stack
                    .iter()
                    .enumerate()
                    .filter_map(|(i, c)| c.face_up_copy().map(|c| (i, c)))
                {
                    let Some(def) = self.registry.get(card) else {
                        continue;
                    };
                    for (idx, eff) in def.effects.iter().enumerate() {
                        if eff.active_at.live_in_breeding_at(i == top)
                            && crate::state::turn_scope_active(self.game.turn, p, eff.turn)
                            && eff.when.responds_to(when)
                            && eff.when.category() == category
                        {
                            out.push(Responder {
                                display_grant: None,
                                origin: Some(EffectOrigin::Card(card.identity)),
                                iid: Some(inst.iid),
                                source: card.number().clone(),
                                effect_idx: idx,
                                controller: p,
                                owned: true,
                                granter: None,
                                granted_source: None,
                                anchor: None,
                            });
                        }
                    }
                }
            }
        }
    }
    /// The same activation prohibition for real OnPlay and an explicitly invoked OnPlay.
    /// Q3903/Q3904: look at the actor, even when the printed program belongs to a donor.
    pub(super) fn on_play_effects_blocked(&self, iid: Iid) -> bool {
        self.invocation_timing_blocked(iid, When::OnPlay)
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn semantic_program_names_the_physical_source_instead_of_its_trash_position() {
        use super::{Activation, RunSite};
        use crate::state::{EffectOrigin, PendingEffect, PendingKind, ZoneAnchor};
        static SOURCE: CardDef = CardDef {
            number: "T-SLOT-SOURCE",
            effects: &[Effect::new(
                When::HandTrashedByEffect,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Trash,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SOURCE]);
        let mut original = Game::new();
        original.players[0].trash.push(SOURCE.number.into());
        original.ensure_card_ids();
        let reference = original.players[0].trash[0].identity;
        let capture = |mut game: Game, ix| {
            let pending = PendingEffect {
                display_grant: None,
                processing: None,
                prior_position: None,
                origin: Some(EffectOrigin::Card(reference)),
                sequence: 1,
                iid: None,
                source: SOURCE.number.into(),
                effect_idx: 0,
                controller: 0,
                event: crate::Event::PhaseStarted(Phase::Main),
                generation: 0,
                owned_scan: false,
                added_timing: None,
                granter: None,
                granted_source: None,
                anchor: Some(ZoneAnchor::Trash { owner: 0, ix }),
                kind: PendingKind::Effect,
            };
            let site = RunSite::pending(&SOURCE.effects[0], &pending, &game);
            let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
            let capture = sim.loop_execution.begin();
            let source = super::EffectSource::effect(SOURCE.number, super::BoxIdx::Effect(0));
            sim.run_activated_at(
                &site,
                None,
                Activation::Pending {
                    pending: &pending,
                    declared: false,
                    inline: false,
                },
                source,
            )
            .unwrap();
            capture.finish().unwrap()
        };
        let first = capture(original.clone(), 0);
        let mut shifted = original;
        shifted.players[0].trash.insert(0, "T-UNRELATED".into());
        shifted.ensure_card_ids();
        assert_eq!(first, capture(shifted, 1));
    }

    // Round 7 (user ruling 甲, 2026-08-25): this window carries no CJK em-dash. The
    // two SECTION headers are pinned on the frontend side (`pickerSections.test.ts` — locale
    // JSON); this is the same scan for the window's own engine-side title, which renders
    // directly above them. `en` is exempt (an em-dash is ordinary Latin typography and the
    // ruling is about the CJK glyph reading as 一); `ja` breaks with 。 and never used one.
    //
    // Round 8 (review N-1) widened this from the doubled 「——」 the convention writes to a
    // SINGLE dash (one reads as 一 exactly as much and is the easier keystroke); round 9
    // measured two more glyphs that still slipped through. The set is every long horizontal
    // rule a CJK keyboard reaches: U+2014 EM DASH (the 「——」 convention doubles this one),
    // U+2015 HORIZONTAL BAR (the JIS 「―」), U+FF0D FULLWIDTH HYPHEN-MINUS 「－」 (what a
    // fullwidth IME emits for the `-` key) and U+2500 BOX DRAWINGS LIGHT HORIZONTAL 「─」,
    // the most 一-like of the four. `en` is exempt (see above); `ja` is scanned.
    const CJK_DASHES: [char; 4] = ['\u{2014}', '\u{2015}', '\u{ff0d}', '\u{2500}'];

    #[test]
    fn the_picker_title_carries_no_cjk_em_dash() {
        let p = &super::PENDING_PICKER_PROMPT;
        for (lang, s) in [
            ("zh-Hant", &p.zh_hant),
            ("zh-Hans", &p.zh_hans),
            ("ja", &p.ja),
        ] {
            assert!(
                !s.contains(CJK_DASHES),
                "{lang} picker title still dashes: {s}"
            );
        }
    }

    #[test]
    fn board_responder_keeps_native_or_granted_actor_after_it_leaves() {
        let reg = Registry::new(vec![&OBS]);
        let mut g = Game::new();
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        for printed in ["T-OBS", "T-DONOR"] {
            let site = super::RunSite::board_responder(
                &OBS.effects[0],
                1,
                printed.into(),
                Some("T-OBS".into()),
                0,
                crate::LiveEvent::PhaseStarted(Phase::Main),
            );
            assert_eq!(
                sim.run_display_source(&site, true).as_deref(),
                Some("T-OBS")
            );
            assert!(sim.run_printed_on(&site).is_none());
        }
    }

    // M4: ONE printed box reacting to BOTH "you play a Digimon" and "your Digimon digivolves"
    // under a single [Once Per Turn] key. The draw is the trigger canary.
    static OBS: CardDef = CardDef {
        number: "T-OBS",
        name: "Observemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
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
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static UP: CardDef = CardDef {
        number: "T-UP",
        name: "Upmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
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
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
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

    fn setup() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 20;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-OBS"]));
        g.players[0].deck = vec!["T-FILL".into(); 6];
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![&OBS, &BASE, &UP, &FILLER])
    }

    // Review (REFACTOR 9 follow-up): `enqueue_played_by_effect_triggers` was migrated onto
    // `scan_instance_for_when`, so a GRANTED `When::WhenPlayedByEffect` (an `installed` effect, §15-13)
    // now fires like every sibling broadcast/observer sweep. Revert the migration (the old stack-only
    // loop with no `installed` scan) → the granted effect is never queued → this fails.
    #[test]
    fn played_by_effect_scans_installed_grants() {
        static PBE: CardDef = CardDef {
            number: "T-PBE",
            name: "PlayedByEffectGrant",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            effects: &[Effect::new(
                When::WhenPlayedByEffect,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Granted,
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
        let reg = Registry::new(vec![&PBE, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 20;
        // A plain field instance that merely CARRIES the granted [… when you play another Digimon …].
        let mut observer = inst(1, &["T-BASE"]);
        observer.installed.push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "T-PBE".into(),
            effect_idx: 0,
            expires: crate::DurationData::Permanent,
        });
        g.players[0].battle.push(observer);
        g.next_iid = 99;
        g.players[0].hand.push("T-BASE".into());
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        // Another Digimon (iid 99) was played by an effect on player 0's side.
        sim.play_card_from_zone(0, Zone::Hand, 0, Payment::WithoutPaying, false, false, 1)
            .unwrap();
        assert!(
            sim.game.pending.iter().any(|pe| pe.source == "T-PBE"),
            "granted When::WhenPlayedByEffect must be enqueued via the installed scan"
        );
    }

    // M4 OPT regression #1: in one turn, a PLAY fires the dual-event effect, then a
    // DIGIVOLVE must NOT fire it again (one box = one §15-14-1 key across both event kinds).
    #[test]
    fn dual_event_opt_play_then_digivolve_fires_once() {
        let reg = registry();
        let mut g = setup();
        g.players[0].hand = vec!["T-BASE".into(), "T-UP".into()];
        let mut e = Engine::new(g, &reg);
        // Play Basemon (gets iid 50) → AnyPlayed broadcast → OBS draws 1.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 2, "T-UP + the OBS trigger draw");
        assert_eq!(c.players[0].deck.len(), 5);
        // Digivolve Basemon → Upmon: the §8-1-3 bonus draw happens, but OBS is OPT-spent.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 50,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // hand: 2 − 1 (T-UP used) + 1 (§8-1-3 bonus) = 2; a second OBS draw would make 3.
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "the dual-event OPT must not fire twice in one turn"
        );
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "bonus draw only — no second trigger"
        );
    }

    // M4 OPT regression #2 (the mirror order): a DIGIVOLVE fires it, then a PLAY must not.
    #[test]
    fn dual_event_opt_digivolve_then_play_fires_once() {
        let reg = registry();
        let mut g = setup();
        g.players[0].battle.push(inst(2, &["T-BASE"]));
        g.players[0].hand = vec!["T-UP".into(), "T-BASE".into()];
        let mut e = Engine::new(g, &reg);
        // Digivolve iid 2 → Upmon: §8-1-3 bonus draw + the OBS trigger draw.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            3,
            "T-BASE + bonus draw + OBS trigger draw"
        );
        assert_eq!(c.players[0].deck.len(), 4);
        // Play the remaining Basemon: AnyPlayed fires, but OBS is OPT-spent → no draw.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "the dual-event OPT must not fire twice in one turn"
        );
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "no draw at all on the second event"
        );
    }

    // ── N4: `WhenOptionUsedOrSecurityRemoved` — one box, one OPT key ──

    // The combined listener: [Once Per Turn] draw 1 on EITHER half.
    static COMBO: CardDef = CardDef {
        number: "T-COMBO",
        name: "Combomon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        effects: &[Effect::new(
            When::WhenOptionUsedOrSecurityRemoved,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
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
    // A green Option whose `[Main]` trashes the opponent's top security card — using it fires
    // BOTH halves (`SecurityRemoved` from the [Main] op, then `OptionUsed`) in one action.
    static MILL_OPT: CardDef = CardDef {
        number: "T-MILL",
        name: "Mill Option",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashSecurityTop { player: 1, n: 1 },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn registry_with(extra: &[&'static CardDef]) -> Registry {
        let mut v: Vec<&'static CardDef> = vec![&OBS, &BASE, &UP, &FILLER];
        v.extend_from_slice(extra);
        Registry::new(v)
    }

    // One action fires BOTH halves (the [Main] security trash → `SecurityRemoved`, then the
    // use completes → `OptionUsed`): the single-effect box must activate exactly ONCE
    // (§15-14-1 — one effect = one OPT key). Splitting it into two effects would draw 2;
    // reverting the `responds_to` arm would draw 0 — the ==1 assertion pins both.
    #[test]
    fn combined_option_security_when_fires_once_across_both_halves() {
        let reg = registry_with(&[&COMBO, &MILL_OPT]);
        let mut g = setup();
        // COMBO is green → it satisfies the option's §4-22 colour requirement itself.
        g.players[0].battle.push(inst(2, &["T-COMBO"]));
        g.players[0].hand = vec!["T-MILL".into()];
        g.players[1].security = vec!["T-SEC".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 1, "the [Main] milled one");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the dual-event OPT fired exactly once across SecurityRemoved + OptionUsed"
        );
        assert_eq!(c.players[0].deck.len(), 5);
    }

    // The SecurityRemoved half alone also matches the combined `When` (via `responds_to` at
    // every `WhenSecurityRemoved` dispatch site — all go through `collect_responders`).
    // Revert the `responds_to` arm → no pending trigger.
    #[test]
    fn combined_when_reacts_to_security_removal_alone() {
        let reg = registry_with(&[&COMBO]);
        let mut g = setup();
        g.players[0].battle.push(inst(2, &["T-COMBO"]));
        g.players[1].security = vec!["T-SEC".into()];
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::TrashSecurityTop { player: 1, n: 1 },
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(
            g.pending.len(),
            1,
            "the combined When responds to the security half"
        );
        assert!(g.pending.iter().all(
            |p| matches!(&p.event, crate::LiveEvent::SecurityRemoved { players, .. } if players == &[1])
        ));
    }

    // ── N5: `WhenPlayedDigivolvingOrAttacking` — one box, three self-triggers,
    //    one OPT key ──

    // ＜Rush＞ so a play→attack can happen in one turn; one digivolve line from red Lv.3.
    static TRI: CardDef = CardDef {
        number: "T-TRI",
        name: "Trimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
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
        properties: &[Property::Rush],
        effects: &[Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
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

    // Answer any engine decision pessimistically (decline blocks / mode 0 / empty pick) until
    // the action settles.
    fn drive_to_idle(e: &mut Engine<'_>, mut r: StepResult) {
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
    }

    // A board with NO standing listeners (the shared `setup`'s OBS would add its own draws).
    fn setup_no_listeners() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 20;
        g.next_iid = 50;
        g.players[0].deck = vec!["T-FILL".into(); 6];
        g
    }

    // N5 OPT regression #1: PLAY fires the triple-event box, an ATTACK the same turn (legal via
    // ＜Rush＞) must NOT fire it again — one box = one §15-14-1 key across all three timings.
    #[test]
    fn triple_event_opt_play_then_attack_fires_once() {
        let reg = registry_with(&[&TRI]);
        let mut g = setup_no_listeners();
        g.players[0].hand = vec!["T-TRI".into()];
        g.players[1].security = vec!["T-FILL".into(); 2];
        let tri_iid = g.next_iid;
        let mut e = Engine::new(g, &reg);
        // Play → Event::Played (the OnPlay self-trigger half) → draw 1.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "the play-half trigger draw");
        assert_eq!(c.players[0].deck.len(), 5);
        // Attack the player (＜Rush＞ beats summoning sickness) → Event::Attacking, OPT-spent.
        let r = e.act(Action::Attack {
            attacker: tri_iid,
            target: crate::AttackTargetData::Player,
        });
        drive_to_idle(&mut e, r);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            5,
            "the attack half must not fire the OPT again in the same turn"
        );
    }

    // N5 OPT regression #2: DIGIVOLVE fires it (the `Event::Digivolved` self-trigger via
    // `emit_digivolved`'s `emit_trigger` half), an ATTACK the same turn must not fire it again.
    #[test]
    fn triple_event_opt_digivolve_then_attack_fires_once() {
        let reg = registry_with(&[&TRI]);
        let mut g = setup_no_listeners();
        g.players[0].battle.push(inst(2, &["T-BASE"]));
        g.players[0].hand = vec!["T-TRI".into()];
        g.players[1].security = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        // Digivolve iid 2 → Trimon: §8-1-3 bonus draw + the digivolve-half trigger draw.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "bonus draw + the digivolve-half trigger draw"
        );
        assert_eq!(c.players[0].deck.len(), 4);
        // Attack with the digivolved Trimon (no summoning sickness — iid 2 wasn't played this
        // turn) → Event::Attacking, but the OPT is spent.
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        drive_to_idle(&mut e, r);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "the attack half must not fire the OPT again in the same turn"
        );
    }

    // ── N7 (ST22-04): Restriction::WhenDigivolvingEffects ────────────────────

    // A base whose INHERITED `[When Digivolving]` draws 1.
    static INHB: CardDef = CardDef {
        number: "T-INHB",
        name: "Inhbasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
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
    // The digivolution top whose PRINTED `[When Digivolving]` draws 1.
    static DTOP: CardDef = CardDef {
        number: "T-DTOP",
        name: "Dtopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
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
        effects: &[Effect::new(
            When::WhenDigivolving,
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
    // A bystander whose worded `WhenYouDigivolve` broadcast draws 1 — must NOT be silenced.
    static WYD: CardDef = CardDef {
        number: "T-WYD",
        name: "Watchdigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::WhenYouDigivolve,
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

    fn n7_setup(restricted: bool) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 20;
        g.next_iid = 50;
        let mut target = inst(1, &["T-INHB"]);
        if restricted {
            target.buffs.push(Buff::rule(
                BuffKind::Restrict(Restriction::WhenDigivolvingEffects),
                crate::DurationData::ThisTurn,
            ));
        }
        g.players[0].battle.push(target);
        g.players[0].battle.push(inst(2, &["T-WYD"]));
        g.players[0].hand = vec!["T-DTOP".into()];
        g.players[0].deck = vec!["T-FILL".into(); 6];
        g
    }

    fn n7_registry() -> Registry {
        Registry::new(vec![&INHB, &DTOP, &WYD, &FILLER])
    }

    // Control: WITHOUT the restriction every box fires — §8-1-3 bonus + printed + inherited
    // `[When Digivolving]` + the bystander's `WhenYouDigivolve` = 4 draws.
    #[test]
    fn unrestricted_digivolve_fires_all_boxes() {
        let reg = n7_registry();
        let mut e = Engine::new(n7_setup(false), &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Three distinct mandatory pendings → the picker; "ask each" keeps order.
        if let Some(DecisionKind::ChoosePendingEffect { options }) =
            e.decision().map(|d| d.kind.selection_kind().clone())
        {
            r = e.answer_choice(Answer::Number(options.len() as i32));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            4,
            "bonus + printed + inherited + bystander"
        );
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // N7: the restricted Digimon's OWN `[When Digivolving]` effects (printed AND inherited)
    // are silent; the §8-1-3 bonus draw and the bystander's `WhenYouDigivolve` broadcast
    // still happen. Revert the gate in `emit_digivolved` and the hand reads 4 → this fails.
    #[test]
    fn when_digivolving_restriction_silences_self_triggers_only() {
        let reg = n7_registry();
        let mut e = Engine::new(n7_setup(true), &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "bonus + bystander only — both self [When Digivolving] boxes silent"
        );
        assert_eq!(c.players[0].deck.len(), 4);
    }

    // ── A7 (ST23-05/09): `WhenDigivolvingOrAttacking` — one box, TWO
    //    self-triggers (digivolve + attack), one OPT key, and NO play half ──

    // ＜Rush＞ so a play→attack can happen in one turn; one digivolve line from red Lv.3.
    static DA: CardDef = CardDef {
        number: "T-DA",
        name: "Duomon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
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
        properties: &[Property::Rush],
        effects: &[Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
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

    // A7 OPT regression: DIGIVOLVE fires the dual-event box (via `emit_digivolved`'s
    // `emit_trigger` half + `responds_to`), an ATTACK the same turn must NOT fire it again —
    // one box = one §15-14-1 key across both timings. Revert the `responds_to` arm → the
    // digivolve draw disappears; split into two effects → the attack draws again.
    #[test]
    fn digivolve_or_attack_opt_fires_once_across_both_halves() {
        let reg = registry_with(&[&DA]);
        let mut g = setup_no_listeners();
        g.players[0].battle.push(inst(2, &["T-BASE"]));
        g.players[0].hand = vec!["T-DA".into()];
        g.players[1].security = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        // Digivolve iid 2 → Duomon: §8-1-3 bonus draw + the digivolve-half trigger draw.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "bonus draw + the digivolve-half trigger draw"
        );
        assert_eq!(c.players[0].deck.len(), 4);
        // Attack with the digivolved Duomon → Event::Attacking, but the OPT is spent.
        let r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        drive_to_idle(&mut e, r);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "the attack half must not fire the OPT again in the same turn"
        );
    }

    // A7 negative + the attack half alone: a PLAY does NOT fire the box at all (no `OnPlay`
    // in its `responds_to` — a hard-play must not match), and since nothing burned the OPT,
    // the SAME-turn attack (legal via ＜Rush＞) then fires it once. Wrongly including
    // `When::OnPlay` would draw on the play AND leave the attack dry → both assertions flip.
    #[test]
    fn play_does_not_fire_digivolve_or_attack_but_attack_does() {
        let reg = registry_with(&[&DA]);
        let mut g = setup_no_listeners();
        g.players[0].hand = vec!["T-DA".into()];
        g.players[1].security = vec!["T-FILL".into(); 2];
        let da_iid = g.next_iid;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 0, "no trigger draw on the play");
        assert_eq!(c.players[0].deck.len(), 6);
        // ＜Rush＞ beats summoning sickness → the attack half fires the still-unspent OPT.
        let r = e.act(Action::Attack {
            attacker: da_iid,
            target: crate::AttackTargetData::Player,
        });
        drive_to_idle(&mut e, r);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            5,
            "the attack half fired exactly once (the play burned nothing)"
        );
    }

    // N7 expiry: the `ThisTurn` restriction ages away at the turn's end — on the holder's
    // next turn the digivolve fires every box again.
    #[test]
    fn when_digivolving_restriction_expires_with_duration() {
        let reg = n7_registry();
        let mut g = n7_setup(true);
        // The turn draw needs a card: an empty deck is a §1-2-3-2 loss at the draw phase.
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::Idle); // p0 turn ends → buff ages away
        assert_eq!(e.act(Action::Pass), StepResult::Idle); // p1 passes back
        assert_eq!(e.committed().turn, 0);
        // p0's new turn drew 1 (deck 6 → 5, hand 2: T-DTOP + the turn draw).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Three distinct mandatory pendings → the picker; "ask each" keeps order.
        if let Some(DecisionKind::ChoosePendingEffect { options }) =
            e.decision().map(|d| d.kind.selection_kind().clone())
        {
            r = e.answer_choice(Answer::Number(options.len() as i32));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // hand: 2 − 1 (T-DTOP used) + 4 draws (bonus + printed + inherited + bystander) = 5.
        assert_eq!(c.players[0].hand.len(), 5, "the restriction lapsed");
        assert_eq!(c.players[0].deck.len(), 1);
    }

    // ── M-A (ST24-11): `WhenSuspendedOrUnderTamerTrashed` — one box, TWO event
    //    kinds (a `Suspended` broadcast + the bespoke under-Tamer-trash owner sweep), one
    //    OPT key ──

    // The combined listener — the ST24-11 Rosemon box-2 shape: [All Turns] [Once Per Turn]
    // draw 1 when an OPPONENT instance suspends OR an effect trashes from under one of the
    // CONTROLLER's Tamers. The scoping is the per-card half: the run branches on the
    // carried Event (the mechanism only guarantees delivery of both halves).
    static ROSE: CardDef = CardDef {
        number: "T-ROSE",
        name: "ロゼモンish",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        effects: &[Effect::new(
            When::WhenSuspendedOrUnderTamerTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    let fire = match ctx.event {
                        crate::LiveEvent::Suspended { ref members } => {
                            members.iter().any(|m| m.owner != ctx.controller)
                        }
                        _ => ctx
                            .event
                            .tamer_stored_trashes()
                            .any(|(_, owner)| owner == ctx.controller),
                    };
                    if !fire {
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
    // [Main]: suspend EVERY battle instance of the controller's opponent (Digimon + Tamers).
    static SUS_OPP: CardDef = CardDef {
        number: "T-SUSOPP",
        name: "Opp-suspendtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let opp = ctx.controller ^ 1;
                    let ops = ctx
                        .game
                        .battle(opp)
                        .map(|i| crate::OpData::Suspend { iid: i.iid() })
                        .collect();
                    Ok(crate::OutcomeData::Sequence(ops))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // [Main]: suspend every OWN battle instance — the suspend-half scoping negative.
    static SUS_OWN: CardDef = CardDef {
        number: "T-SUSOWN",
        name: "Own-suspendtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let ops = ctx
                        .game
                        .battle(ctx.controller)
                        .map(|i| crate::OpData::Suspend { iid: i.iid() })
                        .collect();
                    Ok(crate::OutcomeData::Sequence(ops))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // [Main]: trash the bottom stored card of the controller's first stocked Tamer.
    static TRASHER: CardDef = CardDef {
        number: "T-TRASHER",
        name: "Trashertamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let ops = ctx
                        .game
                        .battle(ctx.controller)
                        .find(|i| i.face_down_under_count() > 0)
                        .map(|i| {
                            vec![crate::OpData::TrashUnderTamerFacedownBottom { tamer: i.iid() }]
                        })
                        .unwrap_or_default();
                    Ok(crate::OutcomeData::Sequence(ops))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A plain storage Tamer (no effects).
    static STORE: CardDef = CardDef {
        number: "T-STORE",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Tamer that ITSELF declares the combined When — the double-enqueue guard probe.
    static COMBOT: CardDef = CardDef {
        number: "T-COMBOT",
        name: "Combotamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::WhenSuspendedOrUnderTamerTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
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

    fn store_inst(iid: Iid, stored: usize) -> Instance {
        let mut t = inst(iid, &["T-STORE"]);
        t.set_stored_facedown(vec!["T-FILL".into(); stored]);
        t
    }

    // The Suspended half delivers through the standard broadcast: an opponent DIGIMON
    // suspending fires the box. Revert the `responds_to` arm → no draw.
    #[test]
    fn combined_when_fires_on_opponent_digimon_suspend() {
        let reg = registry_with(&[&ROSE, &SUS_OPP]);
        let mut g = setup_no_listeners();
        g.players[0].battle.push(inst(1, &["T-ROSE"]));
        g.players[0].battle.push(inst(2, &["T-SUSOPP"]));
        g.players[1].battle.push(inst(3, &["T-BASE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[1].battle[0].suspended, "the opponent suspended");
        assert_eq!(c.players[0].hand.len(), 1, "the suspend half fired");
        assert_eq!(c.players[0].deck.len(), 5);
    }

    // `Sim::suspend` has no card-type gate: an opponent TAMER suspending fires the box too
    // (the ST24-11 wording is "Digimon or Tamers").
    #[test]
    fn combined_when_fires_on_opponent_tamer_suspend() {
        let reg = registry_with(&[&ROSE, &SUS_OPP, &STORE]);
        let mut g = setup_no_listeners();
        g.players[0].battle.push(inst(1, &["T-ROSE"]));
        g.players[0].battle.push(inst(2, &["T-SUSOPP"]));
        g.players[1].battle.push(inst(3, &["T-STORE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle[0].suspended,
            "the opponent Tamer suspended"
        );
        assert_eq!(c.players[0].hand.len(), 1, "a Tamer suspend fires it too");
    }

    // Scoping negative (the run's half): OWN instances suspending must not activate the
    // ST24-11 shape — the broadcast still delivers, the run declines (`owner == controller`),
    // and a declined activation does not burn the OPT.
    #[test]
    fn combined_when_ignores_own_suspend() {
        let reg = registry_with(&[&ROSE, &SUS_OWN]);
        let mut g = setup_no_listeners();
        g.players[0].battle.push(inst(1, &["T-ROSE"]));
        g.players[0].battle.push(inst(2, &["T-SUSOWN"]));
        g.players[0].battle.push(inst(3, &["T-BASE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle[2].suspended, "own Digimon suspended");
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "own-side suspends never fire it"
        );
        assert_eq!(c.players[0].deck.len(), 6);
    }

    // The UnderTamerTrashed half delivers through the bespoke owner-board sweep: the event
    // is subject-keyed to the Tamer, so WITHOUT `enqueue_under_tamer_trashed_observers` the
    // non-Tamer listener would never see it. Revert the sweep call in the op handler → no draw.
    #[test]
    fn combined_when_fires_on_own_under_tamer_trash_via_sweep() {
        let reg = registry_with(&[&ROSE, &TRASHER, &STORE]);
        let mut g = setup_no_listeners();
        g.players[0].battle.push(inst(1, &["T-ROSE"]));
        g.players[0].battle.push(store_inst(2, 1));
        g.players[0].battle.push(inst(3, &["T-TRASHER"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle[1].stored_facedown().is_empty());
        assert_eq!(c.players[0].trash, vec!["T-FILL".to_string()]);
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the trash half fired via the sweep"
        );
        assert_eq!(c.players[0].deck.len(), 5);
    }

    // M-A OPT regression: a suspend fires the box, an under-Tamer trash the SAME turn must
    // not fire it again — one box = one §15-14-1 key across both halves (splitting it into
    // two effects would draw twice).
    #[test]
    fn combined_when_opt_spans_both_halves() {
        let reg = registry_with(&[&ROSE, &SUS_OPP, &TRASHER, &STORE]);
        let mut g = setup_no_listeners();
        g.players[0].battle.push(inst(1, &["T-ROSE"]));
        g.players[0].battle.push(inst(2, &["T-SUSOPP"]));
        g.players[0].battle.push(store_inst(3, 1));
        g.players[0].battle.push(inst(4, &["T-TRASHER"]));
        g.players[1].battle.push(inst(5, &["T-BASE"]));
        let mut e = Engine::new(g, &reg);
        // The suspend half fires (draw 1) and burns the OPT.
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand.len(), 1);
        // The trash half delivers but the OPT is spent — no second draw.
        assert_eq!(e.act(Action::ActivateMain { iid: 4 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-FILL".to_string()],
            "the cost was trashed"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "one OPT key across both halves — no second activation this turn"
        );
        assert_eq!(c.players[0].deck.len(), 5);
    }

    // Double-enqueue guard: a Tamer that ITSELF declares the combined When and pays the
    // trash gets exactly ONE pending entry — the subject-keyed `emit_trigger` (matching via
    // `responds_to`) delivers it, and the sweep skips the subject Tamer. Remove the
    // `inst.iid == tamer` skip → 2 pendings (a double fire).
    #[test]
    fn under_tamer_sweep_never_double_enqueues_the_subject_tamer() {
        let reg = registry_with(&[&COMBOT]);
        let mut g = setup_no_listeners();
        let mut t = inst(1, &["T-COMBOT"]);
        t.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[0].battle.push(t);
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::TrashUnderTamerFacedownBottom { tamer: 1 },
            Some(crate::sim::EffectSource::effect(
                "T-COMBOT",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(
            g.pending.len(),
            1,
            "subject path once, the sweep must skip the subject Tamer"
        );
    }

    // "From under YOUR Tamers": the sweep scans only the trashed-from Tamer OWNER's board —
    // an opponent's under-Tamer trash never reaches this side's combined listener.
    #[test]
    fn under_tamer_sweep_scans_only_the_owners_board() {
        let reg = registry_with(&[&ROSE, &STORE]);
        let mut g = setup_no_listeners();
        g.players[0].battle.push(inst(1, &["T-ROSE"]));
        let mut t = inst(2, &["T-STORE"]);
        t.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[1].battle.push(t);
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::TrashUnderTamerFacedownBottom { tamer: 2 },
            Some(crate::sim::EffectSource::effect(
                "T-ROSE",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.settle().expect("no pause");
        drop(sim);
        assert!(
            g.players[0].hand.is_empty(),
            "the opponent's trash cannot activate an own-side listener"
        );
    }

    // BUG 3: an `installed` granted effect is ONE effect — `emit_attacking` / `emit_digivolved`
    // must enqueue it ONCE per instance, NOT once per digivolution card. Both source CardDefs hold
    // a single matching effect (idx 0) that a host instance carries as an installed grant; the host
    // has a 3-CARD stack, so the pre-fix nested loop would queue the grant 3× (once per stack card).
    // The count must be exactly 1. Revert either fix (nest the `installed` loop back inside the
    // `for (i, card)` stack loop) → 3 pendings → the `== 1` assertion fails.
    static INST_ATK: CardDef = CardDef {
        number: "T-INST-ATK",
        name: "InstAtkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::WhenYouAttack,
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
    static INST_DIGI: CardDef = CardDef {
        number: "T-INST-DIGI",
        name: "InstDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::WhenYouDigivolve,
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

    #[test]
    fn installed_effect_enqueued_once_per_instance_on_attack() {
        let reg = registry_with(&[&INST_ATK]);
        let mut g = setup_no_listeners();
        // A 3-card stack (≥2 digivolution cards) carrying ONE installed `WhenYouAttack` grant.
        let mut host = inst(1, &["T-FILL", "T-FILL", "T-BASE"]);
        host.installed.push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "T-INST-ATK".into(),
            effect_idx: 0,
            expires: crate::DurationData::Permanent,
        });
        g.players[0].battle.push(host);
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.emit_attacking(1, crate::AttackTargetData::Player, 0)
            .unwrap();
        drop(sim);
        let n = g
            .pending
            .iter()
            .filter(|p| p.source == "T-INST-ATK")
            .count();
        assert_eq!(
            n, 1,
            "the installed WhenYouAttack grant fires once, not once per stack card"
        );
    }

    #[test]
    fn installed_effect_enqueued_once_per_instance_on_digivolve() {
        let reg = registry_with(&[&INST_DIGI]);
        let mut g = setup_no_listeners();
        let mut host = inst(1, &["T-FILL", "T-FILL", "T-BASE"]);
        host.installed.push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "T-INST-DIGI".into(),
            effect_idx: 0,
            expires: crate::DurationData::Permanent,
        });
        g.players[0].battle.push(host);
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.emit_digivolved(1, false, false, false, None, false, 0)
            .unwrap();
        drop(sim);
        let n = g
            .pending
            .iter()
            .filter(|p| p.source == "T-INST-DIGI")
            .count();
        assert_eq!(
            n, 1,
            "the installed WhenYouDigivolve grant fires once, not once per stack card"
        );
    }
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;

    static PICK: PromptRef = PromptRef::new("Continue?", "続けますか？", "繼續？", "继续？");
    fn gain<I: crate::IdentityFamily>(delta: i32) -> crate::OpData<I> {
        crate::OpData::GainMemory { player: 0, delta }
    }
    fn parent(ask: bool, ctx: &Ctx) -> RunResult {
        if ask {
            ctx.pick_yesno_prompt(&PICK)?;
        }
        Ok(crate::OutcomeData::then_sequence(
            vec![crate::OpData::ForceAttack {
                attacker: ctx.game.test_reference(1),
                end_of_turn: false,
                suspend: true,
                digimon_only: false,
            }],
            |_, _| Ok(crate::OutcomeData::Sequence(vec![gain(4)])),
        ))
    }
    fn child(ask: bool, ctx: &Ctx) -> RunResult {
        if ask {
            ctx.pick_yesno_prompt(&PICK)?;
        }
        Ok(crate::OutcomeData::Sequence(vec![
            gain(3),
            crate::OpData::EndTheAttack,
        ]))
    }
    const BODY: CardDef = CardDef {
        number: "T-SCOPE",
        name: "T-SCOPE",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    const fn effect(when: When, run: fn(&crate::ActivationCtx) -> RunResult) -> Effect {
        Effect::new(
            when,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run,
            },
        )
    }
    static PARENT_ASKS: CardDef = CardDef {
        effects: &[
            effect(When::Main, |ctx| parent(true, ctx)),
            effect(When::WhenAttacking, |ctx| child(false, ctx)),
            effect(When::OnPlay, |_| {
                Ok(crate::OutcomeData::Sequence(vec![gain(1)]))
            }),
            effect(When::EndOfAttack, |_| {
                Ok(crate::OutcomeData::Sequence(vec![gain(-4)]))
            }),
        ],
        ..BODY
    };
    static CHILD_ASKS: CardDef = CardDef {
        effects: &[
            effect(When::Main, |ctx| parent(false, ctx)),
            effect(When::WhenAttacking, |ctx| child(true, ctx)),
            effect(When::OnPlay, |_| {
                Ok(crate::OutcomeData::Sequence(vec![gain(1)]))
            }),
            effect(When::EndOfAttack, |_| {
                Ok(crate::OutcomeData::Sequence(vec![gain(-4)]))
            }),
        ],
        ..BODY
    };
    fn pending(index: usize) -> PendingEffect {
        PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: Some(EffectOrigin::Card(CardRefId {
                cid: crate::internals::card_instance::Cid(1),
                generation: 0,
            })),
            sequence: 0,
            iid: Some(1),
            source: "T-SCOPE".into(),
            effect_idx: index,
            controller: 0,
            event: crate::LiveEvent::InvokedOnPlay { iid: 1 },
            generation: 0,
            owned_scan: false,
            added_timing: None,
            granter: None,
            granted_source: None,
            anchor: None,
            kind: PendingKind::Effect,
        }
    }
    fn board() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.next_iid = 10;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["T-SCOPE".into()]));
        game.pending = vec![pending(2), pending(2)];
        game
    }
    fn nested(card: &'static CardDef, expected: i32) {
        let reg = Registry::new(vec![card]);
        let initial = board();
        let child_asks = std::ptr::eq(card, &CHILD_ASKS);
        let mut actual = initial.clone();
        let prefix = if child_asks {
            vec![Answer::Number(2)]
        } else {
            Vec::new()
        };
        let mut sim = Sim::new(&mut actual, &reg, &prefix);
        assert!(sim.run_effect(&pending(0)).is_err());
        let scope = sim.asking_read_scope;
        assert!(scope.is_some());
        let mut game = initial.clone();
        let mut answers = prefix.clone();
        answers.push(Answer::Bool(true));
        let mut sim = Sim::new(&mut game, &reg, &answers);
        let siblings = if child_asks {
            Vec::new()
        } else {
            sim.game.pending.clone()
        };
        sim.probe = Some(ProbeRun::new(0, prefix.len()));
        sim.probe.as_mut().unwrap().asking_read_scope = scope;
        let pause = sim.run_effect(&pending(0)).unwrap_err();
        assert_eq!(pause.0.prompt.label.as_ref().unwrap().en, PROBE_EFFECT.en);
        assert_eq!(
            sim.game.memory, expected,
            "only the selected body and descendants resolve"
        );
        sim.restore_probe_siblings();
        assert_eq!(
            sim.game.pending, siblings,
            "identical siblings retain their separate IDs"
        );
        assert!(!sim.probe.as_ref().unwrap().ordering_stop);

        let expected_live = 3 + initial.pending.len() as i32;
        let mut live = initial;
        if !child_asks {
            answers.push(Answer::Number(2));
        }
        let mut sim = Sim::new(&mut live, &reg, &answers);
        assert!(sim.run_effect(&pending(0)).is_ok());
        assert_eq!(
            sim.game.memory, expected_live,
            "unprobed resolution retains siblings and parent tail"
        );
        assert!(sim.game.pending.is_empty());
    }
    #[test]
    fn parent_question_includes_nested_child_but_parks_existing_siblings() {
        nested(&PARENT_ASKS, 3);
    }
    #[test]
    fn child_question_keeps_parent_prefix_but_stops_before_end_of_attack() {
        nested(&CHILD_ASKS, 9);
    }
    #[test]
    fn keyword_queued_bodies_share_completion_even_on_early_return() {
        let reg = Registry::new(vec![&PARENT_ASKS]);
        for kind in [PendingKind::Fortitude, PendingKind::Ascension] {
            let mut game = board();
            let mut sim = Sim::new(&mut game, &reg, &[]);
            sim.used = 1;
            sim.probe = Some(ProbeRun::new(0, 0));
            let pe = PendingEffect {
                display_grant: None,
                kind,
                anchor: None,
                ..pending(0)
            };
            assert!(sim.run_effect(&pe).is_err());
            assert_eq!(sim.game.memory, 0);
            sim.restore_probe_siblings();
            assert_eq!(sim.game.pending.len(), 2);
        }
    }
    #[test]
    fn ascension_question_moves_the_card_then_stops() {
        let reg = Registry::new(vec![&PARENT_ASKS]);
        let mut game = board();
        game.players[0].trash.push("T-SCOPE".into());
        let pe = PendingEffect {
            display_grant: None,
            kind: PendingKind::Ascension,
            iid: None,
            anchor: Some(ZoneAnchor::Trash { owner: 0, ix: 0 }),
            ..pending(0)
        };
        let mut draft = game.clone();
        let mut actual = Sim::new(&mut draft, &reg, &[]);
        assert!(actual.run_effect(&pe).is_err());
        let scope = actual.asking_read_scope;
        assert!(scope.is_some());
        let answers = [Answer::Bool(true)];
        let mut sim = Sim::new(&mut game, &reg, &answers);
        sim.probe = Some(ProbeRun::new(0, 0));
        sim.probe.as_mut().unwrap().asking_read_scope = scope;
        assert!(sim.run_effect(&pe).is_err());
        assert!(sim.game.players[0].trash.is_empty());
        assert_eq!(sim.game.players[0].security.len(), 1);
        assert_eq!(sim.game.memory, 0);
    }
    #[test]
    fn fortitude_resolves_its_on_play_descendant_without_siblings() {
        let reg = Registry::new(vec![&PARENT_ASKS]);
        let mut game = board();
        game.players[0].trash.push("T-SCOPE".into());
        let mut sim = Sim::new(&mut game, &reg, &[]);
        sim.used = 1;
        sim.probe = Some(ProbeRun::new(0, 0));
        let pe = PendingEffect {
            display_grant: None,
            kind: PendingKind::Fortitude,
            iid: None,
            anchor: Some(ZoneAnchor::Trash { owner: 0, ix: 0 }),
            ..pending(0)
        };
        assert!(sim.run_effect(&pe).is_err());
        assert_eq!(sim.game.memory, 1);
        assert!(sim.game.players[0].trash.is_empty());
        assert_eq!(sim.game.players[0].battle.len(), 2);
        sim.restore_probe_siblings();
        assert_eq!(sim.game.pending.len(), 2);
    }

    #[test]
    fn enqueue_exhaustion_records_an_action_fault() {
        let reg = Registry::new(vec![&PARENT_ASKS]);
        let mut game = board();
        let mut sim = Sim::new(&mut game, &reg, &[]);
        sim.game.next_pending_sequence = u64::MAX;
        let before = sim.game.pending.clone();
        sim.queue_pending(pending(0)).unwrap();
        assert_eq!(sim.game.pending, before);
        assert_eq!(
            sim.take_fault(),
            Some(EngineFault::PendingSequenceExhausted)
        );
    }
}

impl Reader<'_> {
    /// Added timings retain the printed program and its usage identity (Q2614/Q2615).
    fn effect_responds_at(&self, actor: Iid, eff: &Effect, when: When) -> bool {
        if self
            .find_field_instance(actor)
            .is_some_and(|(owner, _, _)| {
                !crate::state::turn_scope_active(self.game.turn, owner, eff.turn)
            })
        {
            return false;
        }
        eff.when.responds_to(when)
            || (eff.when.category() == Category::Trigger
                && when.category() == Category::Trigger
                && self
                    .board
                    .added_timings(self.registry, actor)
                    .iter()
                    .any(|(from, added)| eff.when.responds_to(*from) && added.responds_to(when)))
    }

    fn effect_matches_query(
        &self,
        actor: Iid,
        effect: &Effect,
        timing: When,
        query: FieldEffectQuery,
    ) -> bool {
        if matches!(query, FieldEffectQuery::Responding) {
            return self.effect_responds_at(actor, effect, timing);
        }
        effect.when.includes_timing(timing)
            || (effect.when.category() == Category::Trigger
                && timing.category() == Category::Trigger
                && self
                    .board
                    .added_timings(self.registry, actor)
                    .iter()
                    .any(|(from, added)| {
                        effect.when.includes_timing(*from) && added.includes_timing(timing)
                    }))
    }

    /// §15-14-5-1: a security-icon trigger also needs a face-up source at activation.
    fn pending_security_available(&self, pe: &PendingEffect) -> bool {
        let Some(ZoneAnchor::Security { owner, ix }) = pe.anchor else {
            return true;
        };
        if pe.kind != PendingKind::Effect {
            return true;
        }
        let Some(eff) = self
            .registry
            .get(&pe.source)
            .and_then(|card| card.effects.get(pe.effect_idx))
        else {
            return true;
        };
        eff.active_at != ActiveAt::Security
            || eff.when == When::Security
            || self
                .game
                .players
                .get(owner)
                .and_then(|player| player.security.get(ix))
                .is_some_and(|card| card.faceup)
    }

    /// §15-4-4: the host must still carry the same source and an applicable effect box.
    fn pending_still_owned(&self, pe: &PendingEffect, eff: &'static Effect) -> bool {
        if !crate::state::turn_scope_active(self.game.turn, pe.controller, eff.turn) {
            return false;
        }
        // §15-15-5-4 / §15-4-4-4: immunity removes a granted box before activation.
        if pe.iid.is_some_and(|iid| {
            self.granted_box_is_dormant(
                iid,
                &pe.source,
                pe.effect_idx,
                pe.granter,
                pe.origin.as_ref(),
                pe.granted_source,
            )
        }) {
            return false;
        }
        if !self.pending_security_available(pe) {
            return false;
        }
        if !pe.owned_scan {
            return true;
        }
        let Some(iid) = pe.iid else {
            return true;
        };
        if pe
            .added_timing
            .is_some_and(|when| !self.effect_responds_at(iid, eff, when))
        {
            return false;
        }
        self.owns_effect(iid, &pe.source, pe.effect_idx, pe.origin.clone(), eff)
    }

    fn owns_effect(
        &self,
        iid: Iid,
        source: &str,
        effect_idx: usize,
        origin: Option<EffectOrigin>,
        eff: &'static Effect,
    ) -> bool {
        if crate::state::effect_source_copies(
            self.game,
            self.registry,
            iid,
            source,
            effect_idx,
            eff,
        )
        .into_iter()
        .any(|copy| {
            origin.is_some() && crate::state::effect_copy_origin(self.game, iid, copy) == origin
        }) {
            return true;
        }
        let mut grants = Vec::new();
        match origin {
            Some(EffectOrigin::BoardGrant { .. }) => self.collect_board_granted_responders(
                eff.when.category(),
                eff.when,
                Some(iid),
                &mut grants,
                FieldEffectQuery::Responding,
            ),
            Some(EffectOrigin::Granted { .. }) => self.collect_timed_aura_responders(
                eff.when.category(),
                eff.when,
                Some(iid),
                &mut grants,
                FieldEffectQuery::Responding,
            ),
            _ => return false,
        }
        grants
            .iter()
            .any(|r| r.origin == origin && r.source == source && r.effect_idx == effect_idx)
    }

    pub(super) fn collect_field_responders(
        &self,
        when: When,
        category: Category,
        subject: Option<Iid>,
        out: &mut Vec<Responder>,
    ) {
        self.collect_field_effects(when, category, subject, out, FieldEffectQuery::Responding);
    }

    fn collect_field_effects(
        &self,
        when: When,
        category: Category,
        subject: Option<Iid>,
        out: &mut Vec<Responder>,
        query: FieldEffectQuery,
    ) {
        for p in 0..2 {
            for inst in &self.game.players[p].battle {
                if subject.is_some_and(|s| s != inst.iid) {
                    continue;
                }
                let top = inst.stack.len().saturating_sub(1);
                for (i, card) in inst
                    .stack
                    .iter()
                    .enumerate()
                    .filter_map(|(i, c)| c.face_up_copy().map(|c| (i, c)))
                {
                    let loc = if i == top {
                        ActiveAt::Top
                    } else {
                        ActiveAt::Inherited
                    };
                    if let Some(def) = self.registry.get(card) {
                        for (idx, eff) in def.effects.iter().enumerate() {
                            // M4: `responds_to` (not `==`) so the dual-event
                            // `WhenPlayedOrYouDigivolve` also reacts to the `WhenPlayed` half.
                            if self.effect_matches_query(inst.iid, eff, when, query)
                                && eff.active_at == loc
                                && eff.when.category() == category
                            {
                                out.push(Responder {
                                    display_grant: None,
                                    origin: Some(EffectOrigin::Card(card.identity)),
                                    iid: Some(inst.iid),
                                    source: card.number().clone(),
                                    effect_idx: idx,
                                    controller: p,
                                    owned: true,
                                    granter: None,
                                    granted_source: None,
                                    anchor: None,
                                });
                            }
                        }
                    }
                }
                // L1-4 §4-3-5: a Digimon gains its link cards' `[Link Effect]` triggers —
                // scanned at `ActiveAt::Link` with the HOST as the acting instance, so the
                // resolved effect reads/acts as the linked Digimon's own, with the link copy's
                // allowance. `When::WhenLinking` never arrives
                // here (its bespoke enqueue lives in `complete_link` — see Event::Linked).
                for card in &inst.links {
                    if let Some(def) = self.registry.get(card) {
                        for (idx, eff) in def.effects.iter().enumerate() {
                            if self.effect_matches_query(inst.iid, eff, when, query)
                                && eff.active_at == ActiveAt::Link
                                && eff.when.category() == category
                            {
                                out.push(Responder {
                                    display_grant: None,
                                    origin: Some(EffectOrigin::Card(card.identity)),
                                    iid: Some(inst.iid),
                                    source: card.number().clone(),
                                    effect_idx: idx,
                                    controller: p,
                                    owned: true,
                                    granter: None,
                                    granted_source: None,
                                    anchor: None,
                                });
                            }
                        }
                    }
                }
                for ins in &inst.installed {
                    if let Some(eff) = self
                        .registry
                        .get(&ins.source)
                        .and_then(|d| d.effects.get(ins.effect_idx))
                        && self.effect_matches_query(inst.iid, eff, when, query)
                        && eff.when.category() == category
                    {
                        out.push(Responder {
                            display_grant: ins.display_origin.clone(),
                            origin: Some(EffectOrigin::Granted {
                                host: inst.iid,
                                id: ins.id,
                            }),
                            iid: Some(inst.iid),
                            source: ins.source.clone(),
                            effect_idx: ins.effect_idx,
                            controller: p,
                            owned: true,
                            granter: ins.granter,
                            granted_source: ins.granted_source,
                            anchor: None,
                        });
                    }
                }
                // M3 (BT10-011 Canoweissmon): absorbed TOP-BOX effects of matching
                // under-cards fire FOR this instance (Q1939/Q1943). The `source` is the under-card
                // (so its `run` resolves), keyed at `iid: Some(inst.iid)` — a subject-keyed event
                // (e.g. `Event::Digivolved`, subject = the digivolving instance) reaches it because
                // the instance is the subject. The absorbed effect is gained by the carrier, so a
                // matching under-card's `[When Digivolving]` activates when the carrier digivolves.
                // NEW-2: DarknessBagramon also gains the `[All Turns]` boxes of its Lv6
                // [Bagra Army] under-cards (`absorbed_all_turns_effects`) — chained here so they are
                // delivered as its own board-observer triggers alongside the by-name absorb.
                for (source_copy, idx, eff) in
                    crate::state::acquired_effects(&inst.stack, self.registry, self.game.turn, p)
                {
                    if self.effect_matches_query(inst.iid, eff, when, query)
                        && eff.when.category() == category
                    {
                        out.push(Responder {
                            display_grant: None,
                            origin: Some(source_copy.origin(inst.iid)),
                            iid: Some(inst.iid),
                            source: source_copy.donor.number().clone(),
                            effect_idx: idx,
                            controller: p,
                            owned: true,
                            granter: None,
                            granted_source: None,
                            anchor: None,
                        });
                    }
                }
            }
        }
        self.collect_board_granted_responders(category, when, subject, out, query);
        self.collect_timed_aura_responders(category, when, subject, out, query);
    }

    /// Possession ignores activation limits while retaining the grant's immunity gate.
    pub(crate) fn holds_effect_timing(&self, actor: Iid, timing: When) -> bool {
        let mut held = Vec::new();
        self.collect_field_effects(
            timing,
            timing.category(),
            Some(actor),
            &mut held,
            FieldEffectQuery::Held,
        );
        held.iter().any(|source| {
            !self.granted_box_is_dormant(
                actor,
                &source.source,
                source.effect_idx,
                source.granter,
                source.origin.as_ref(),
                source.granted_source,
            )
        })
    }

    /// The effects a particular field actor holds, using the same ownership surfaces
    /// as real triggers. Main invocations also need inherited and granted Main boxes.
    pub(crate) fn holds_blitz(&self, actor: Iid) -> bool {
        let mut held = Vec::new();
        for when in [When::WhenDigivolving, When::OnPlay] {
            self.collect_field_responders(when, when.category(), Some(actor), &mut held);
        }
        held.iter().any(|source| {
            self.registry
                .get(&source.source)
                .is_some_and(|card| card.blitz_effects.contains(&source.effect_idx))
                && !self.granted_box_is_dormant(
                    actor,
                    &source.source,
                    source.effect_idx,
                    source.granter,
                    source.origin.as_ref(),
                    source.granted_source,
                )
        })
    }

    pub(super) fn held_effect_boxes(&self, actor: Iid, when: When) -> Vec<Responder> {
        let Some((owner, zone, ix)) = self.find_field_instance(actor) else {
            return Vec::new();
        };
        if zone == FieldZone::Breeding {
            // Breeding only exposes its explicitly enabled printed Main, never inherited grants.
            if when != When::Main {
                return Vec::new();
            }
            let Some(card) = self.game.players[owner]
                .breeding
                .get(ix)
                .and_then(|inst| inst.stack.last())
                .and_then(StackCard::face_up_copy)
            else {
                return Vec::new();
            };
            let Some(def) = self
                .board
                .live_field_top(self.registry, actor)
                .filter(|def| def.main_in_breeding())
            else {
                return Vec::new();
            };
            return def
                .effects()
                .iter()
                .enumerate()
                .filter(|(idx, eff)| {
                    eff.when == when
                        && eff.active_at == ActiveAt::Top
                        && !self.at_cap(card, *idx, eff, Some(EffectOrigin::Card(card.identity)))
                })
                .map(|(effect_idx, _)| Responder {
                    display_grant: None,
                    origin: Some(EffectOrigin::Card(card.identity)),
                    iid: Some(actor),
                    source: card.number().clone(),
                    effect_idx,
                    controller: owner,
                    owned: false,
                    granter: None,
                    granted_source: None,
                    anchor: None,
                })
                .collect();
        }
        if self.invocation_timing_blocked(actor, when) {
            return Vec::new();
        }
        let mut out = Vec::new();
        let category = when.category();
        self.collect_field_responders(when, category, Some(actor), &mut out);
        out.retain(|candidate| {
            self.registry
                .get(&candidate.source)
                .and_then(|d| d.effects.get(candidate.effect_idx))
                .is_some_and(|eff| {
                    !self.at_cap(
                        &candidate.source,
                        candidate.effect_idx,
                        eff,
                        candidate.origin.clone(),
                    ) && !self.granted_box_is_dormant(
                        actor,
                        &candidate.source,
                        candidate.effect_idx,
                        candidate.granter,
                        candidate.origin.as_ref(),
                        candidate.granted_source,
                    )
                })
        });
        out
    }

    fn collect_board_granted_responders(
        &self,
        category: Category,
        when: When,
        subject: Option<Iid>,
        out: &mut Vec<Responder>,
        query: FieldEffectQuery,
    ) {
        for sp in 0..self.game.players.len() {
            for src in &self.game.players[sp].battle {
                let mut declarations = Vec::new();
                crate::state::for_each_stack_effect_set(
                    &src.stack,
                    self.registry,
                    self.game.turn,
                    sp,
                    src.iid,
                    |set, location, origin| {
                        for (index, grant) in
                            set.definition.granted_board_effects.iter().enumerate()
                        {
                            if grant.active_at == location
                                && set.subset.includes(grant.turn, None)
                                && crate::state::turn_scope_active(self.game.turn, sp, grant.turn)
                            {
                                declarations.push((set.definition, origin.clone(), index, grant));
                            }
                        }
                    },
                );
                for (src_def, origin, grant_index, grant) in declarations {
                    let (donor, acquisition) = match origin {
                        EffectOrigin::Card(card) => (card, None),
                        origin @ EffectOrigin::Absorbed { donor, .. } => {
                            (donor, Some(Box::new(origin)))
                        }
                        _ => continue,
                    };
                    // The grant's run is `effects[grant_effect_idx]` of the GRANTING card; it must
                    // react to this event's timing + category to fire now.
                    let Some(eff) = src_def.effects.get(grant.grant_effect_idx) else {
                        continue;
                    };
                    if eff.when.category() != category {
                        continue;
                    }
                    // Add a responder for every RECIPIENT instance matching the grant's side +
                    // predicate. A subject-keyed `when` restricts to the subject (so a granted
                    // `[When Attacking]` fires only for the attacker, not every Lv.3 Digimon).
                    for rp in 0..self.game.players.len() {
                        let side_ok = match grant.side {
                            GrantSide::Yours | GrantSide::YourOther => rp == sp,
                            GrantSide::Opponents => rp != sp,
                            GrantSide::Both => true,
                        };
                        if !side_ok {
                            continue;
                        }
                        for rec in &self.game.players[rp].battle {
                            if subject.is_some_and(|s| s != rec.iid) {
                                continue; // subject-keyed underlying timing
                            }
                            // §1 "other": the granter never grants itself. Per-INSTANCE,
                            // not per-card — two copies of the granting card each grant the other
                            // one, which is what "your other Digimon" says and what a name check
                            // (BT10-056's old stand-in) could not express.
                            if grant.side == GrantSide::YourOther && rec.iid == src.iid {
                                continue;
                            }
                            // The recipient is asked as it STANDS (§15-8-2 re-reads a
                            // continuous grant every time this runs), so a renamed / recoloured
                            // Digimon and a Tamer the board treats as a Digimon answer for what
                            // they are now, not for what they print.
                            let matches_recipient = crate::cards::common::top_card_def(
                                self.board,
                                self.registry,
                                rec.iid,
                            )
                            .is_some_and(|live| (grant.recipient)(&live));
                            if matches_recipient
                                && self.effect_matches_query(rec.iid, eff, when, query)
                            {
                                out.push(Responder {
                                    display_grant: Some(FieldEffectOrigin {
                                        card: src_def.number.to_owned(),
                                        controller: Some(sp),
                                        actor: Some(src.iid),
                                        source_instance: Some(src.iid),
                                        inherited: grant.active_at == ActiveAt::Inherited,
                                        link: grant.active_at == ActiveAt::Link,
                                        acquired: acquisition.is_some(),
                                        effect_ref: src_def
                                            .effect_texts
                                            .iter()
                                            .find(|text| {
                                                text.passive.contains(
                                                    &PassiveEffectRef::BoardGrant(grant_index),
                                                )
                                            })
                                            .map(|text| EffectRef {
                                                card: src_def.number.to_owned(),
                                                id: text.id.to_owned(),
                                            }),
                                        ..FieldEffectOrigin::default()
                                    }),
                                    origin: Some(EffectOrigin::BoardGrant {
                                        host: rec.iid,
                                        actor: Some(src.iid),
                                        donor,
                                        acquisition: acquisition.clone(),
                                        grant: grant_index,
                                    }),
                                    iid: Some(rec.iid),
                                    source: src_def.number.to_owned(),
                                    effect_idx: grant.grant_effect_idx,
                                    controller: rp,
                                    owned: true,
                                    granter: Some(sp),
                                    granted_source: crate::state::GrantedSource::capture(
                                        self.board,
                                        self.registry,
                                        src.iid,
                                    )
                                    .map(|mut source| {
                                        source.inherited = grant.active_at == ActiveAt::Inherited;
                                        source
                                    }),
                                    anchor: None,
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    fn collect_timed_aura_responders(
        &self,
        category: Category,
        when: When,
        subject: Option<Iid>,
        out: &mut Vec<Responder>,
        query: FieldEffectQuery,
    ) {
        for aura in &self.game.timed_auras {
            let Some((source, idx)) = &aura.effect else {
                continue; // hot-path skip: almost every aura grants only DP/keyword
            };
            if aura.controller >= self.game.players.len() {
                continue;
            }
            let Some(eff) = self.registry.get(source).and_then(|d| d.effects.get(*idx)) else {
                continue;
            };
            if eff.when.category() != category {
                continue;
            }
            // The recipient side, relative to the aura's controller (`AuraSide::Opponent` = the
            // controller's opponent's board — Ice Wall grants the "lose memory" body to the OPPONENT).
            let recipient_side = match aura.side {
                crate::state::AuraSide::Own => aura.controller,
                crate::state::AuraSide::Opponent => 1 - aura.controller,
            };
            if recipient_side >= self.game.players.len() {
                continue;
            }
            for rec in &self.game.players[recipient_side].battle {
                if subject.is_some_and(|s| s != rec.iid) {
                    continue; // subject-keyed underlying timing (e.g. only the attacker)
                }
                // The SAME recipient criteria `collect_modifiers` applies to the aura's
                // continuous payloads gate the granted effect too — one judgement, so an aura can
                // never grant its keyword to one set of Digimon and its effect to another.
                if !crate::state::timed_aura_recipient_ok(self.board, self.registry, aura, rec.iid)
                {
                    continue;
                }
                // Only a field Digimon receives a Digimon-worded granted trigger.
                if self.board.is_field_digimon(self.registry, rec.iid)
                    && self.effect_matches_query(rec.iid, eff, when, query)
                {
                    out.push(Responder {
                        display_grant: crate::view::timed_aura_origin(aura),
                        origin: Some(EffectOrigin::Granted {
                            host: rec.iid,
                            id: aura.id,
                        }),
                        iid: Some(rec.iid),
                        source: source.clone(),
                        effect_idx: *idx,
                        controller: recipient_side,
                        owned: true,
                        granter: Some(aura.controller),
                        granted_source: aura.provenance.map(|provenance| {
                            crate::state::GrantedSource {
                                iid: provenance.source_iid,
                                types: provenance.source_types,
                                inherited: false,
                            }
                        }),
                        anchor: None,
                    });
                }
            }
        }
    }

    pub(super) fn own_security_boxes(&self, actor: Iid) -> Vec<Responder> {
        let Some((owner, ix)) = self.find_instance(actor) else {
            return Vec::new();
        };
        if self.invocation_timing_blocked(actor, When::Security) {
            return Vec::new();
        }
        let Some(card) = self.game.players[owner].battle[ix]
            .stack
            .last()
            .and_then(StackCard::face_up_copy)
        else {
            return Vec::new();
        };
        let Some(def) = self.registry.get(card) else {
            return Vec::new();
        };
        def.effects
            .iter()
            .enumerate()
            .filter(|(index, eff)| {
                eff.when == When::Security
                    && eff.active_at == ActiveAt::Security
                    && !self.at_cap(card, *index, eff, Some(EffectOrigin::Card(card.identity)))
            })
            .map(|(effect_idx, _)| Responder {
                display_grant: None,
                origin: Some(EffectOrigin::Card(card.identity)),
                iid: Some(actor),
                source: card.number().clone(),
                effect_idx,
                controller: owner,
                owned: false,
                granter: None,
                granted_source: None,
                anchor: None,
            })
            .collect()
    }

    pub(crate) fn has_invocable_held_effect(&self, actor: Iid, when: When) -> bool {
        !self.held_effect_boxes(actor, when).is_empty()
    }

    fn invocation_timing_blocked(&self, actor: Iid, when: When) -> bool {
        let restriction = match when {
            When::OnPlay => {
                if self
                    .find_instance(actor)
                    .is_some_and(|(p, _)| self.game.cant_on_play_effects_by == Some(p))
                {
                    return true;
                }
                Restriction::OnPlayEffects
            }
            When::Security => {
                return self.find_instance(actor).is_some_and(|(owner, _)| {
                    self.game.security_effects_suppressed_by == Some(1 - owner)
                });
            }
            When::WhenDigivolving => Restriction::WhenDigivolvingEffects,
            When::WhenAttacking => Restriction::WhenAttackingEffects,
            _ => return false,
        };
        self.board.restricted(self.registry, actor, restriction)
    }

    pub(in crate::internals) fn granted_box_is_dormant(
        &self,
        actor: Iid,
        source: &str,
        index: usize,
        granter: Option<Pid>,
        origin: Option<&EffectOrigin>,
        granted_source: Option<crate::state::GrantedSource>,
    ) -> bool {
        granter.is_some_and(|granter| {
            self.board.effect_is_dormant(
                self.registry,
                actor,
                EffectProvenance {
                    source_iid: granted_source.and_then(|s| s.iid).or(match origin {
                        Some(EffectOrigin::BoardGrant { actor, .. }) => *actor,
                        _ => None,
                    }),
                    granter,
                    source_types: EffectSource::granted(
                        source,
                        Some(granter),
                        BoxIdx::Effect(index),
                    )
                    .on_instance(match origin {
                        Some(EffectOrigin::BoardGrant { actor, .. }) => *actor,
                        _ => None,
                    })
                    .with_granted_source(granted_source)
                    .card_types(self.board, self.registry),
                },
            )
        })
    }
}

/// What one placement put under a host: the cards an effect may reference, and how many
/// face-down cards arrived with no card information (§4-7-9).
pub(super) struct PlacedUnder {
    pub(super) named: Vec<CardId>,
    pub(super) face_down: usize,
}

#[cfg(test)]
mod added_timing_tests {
    use super::*;

    fn registry(numbers: &[&str]) -> Registry {
        Registry::new(
            numbers
                .iter()
                .map(|n| crate::cards::card(n).unwrap())
                .collect(),
        )
    }

    fn instance(iid: Iid, stack: &[&str]) -> Instance {
        Instance::new(iid, stack.iter().map(|s| s.to_string()).collect())
    }

    fn board(stack: &[&str]) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.next_iid = 20;
        game.players[0].battle.push(instance(1, stack));
        game
    }

    #[test]
    fn q2614_added_timing_does_not_invent_a_nonbattle_deletion() {
        let reg = registry(&["BT16-015", "BT9-109", "EX4-053"]);
        let mut game = board(&["EX4-053", "BT9-109", "BT16-015"]);
        game.players[1].hand.push("BT9-109".into());
        let mut sim = Sim::new(&mut game, &reg, &[]);
        sim.emit_trigger(crate::LiveEvent::AttackEnded { attacker: 1 }, 0)
            .unwrap();
        let pending = sim
            .game
            .pending
            .iter()
            .find(|p| p.source == "EX4-053")
            .unwrap()
            .clone();
        assert_eq!(pending.added_timing, Some(When::EndOfAttack));
        assert!(matches!(
            pending.event,
            crate::LiveEvent::AttackEnded { attacker: 1 }
        ));
        sim.run_effect(&pending).unwrap();
        assert_eq!(sim.game.players[1].hand.len(), 1);
        assert!(sim.game.players[1].trash.is_empty());
    }

    #[test]
    fn q2615_pending_loses_added_timing_after_platinumsukamon_dedigivolves() {
        let reg = registry(&["BT16-015", "BT16-011", "BT13-014", "BT11-016", "BT13-065"]);
        let mut game = board(&["BT16-011", "BT13-014", "BT11-016", "BT16-015"]);
        game.players[1].battle.push(instance(10, &["BT13-065"]));
        game.players[1].security.push("BT13-065".into());
        let answers = [Answer::Iids(vec![10]), Answer::Iids(vec![1])];
        let mut sim = Sim::new(&mut game, &reg, &answers);
        sim.emit_trigger(crate::LiveEvent::AttackEnded { attacker: 1 }, 0)
            .unwrap();
        let find = |g: &Game, n: &str| g.pending.iter().find(|p| p.source == n).unwrap().clone();
        let later = find(sim.game, "BT16-011");
        let first = find(sim.game, "BT13-014");
        sim.run_effect(&first).unwrap();
        let platinum = find(sim.game, "BT13-065");
        sim.run_effect(&platinum).unwrap();
        assert_eq!(sim.top_face(1).as_deref(), Some("BT11-016"));
        sim.run_effect(&later).unwrap();
        assert_eq!(sim.game.players[1].security.len(), 1);
    }

    #[test]
    fn an_added_timing_and_its_original_share_one_usage_identity_after_serialization() {
        static SOURCE: CardDef = CardDef {
            number: "T-TIMED",
            name: "T-TIMED",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            level: CardNumber::new(3),
            effects: &[Effect::new(
                When::OnDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &SOURCE,
            crate::cards::card("BT16-015").unwrap(),
            crate::cards::card("BT9-109").unwrap(),
        ]);
        let mut game = board(&["T-TIMED", "BT9-109", "BT16-015"]);
        let mut sim = Sim::new(&mut game, &reg, &[]);
        sim.emit_trigger(crate::LiveEvent::AttackEnded { attacker: 1 }, 0)
            .unwrap();
        let bytes = serde_json::to_vec(sim.game).unwrap();
        let mut restored: Game = serde_json::from_slice(&bytes).unwrap();
        let pending = restored
            .pending
            .iter()
            .find(|p| p.source == "T-TIMED")
            .unwrap()
            .clone();
        let mut sim = Sim::new(&mut restored, &reg, &[]);
        sim.run_effect(&pending).unwrap();
        assert_eq!(sim.game.memory, 6);
        sim.run_effect(&pending).unwrap();
        assert_eq!(sim.game.memory, 6);
        assert!(
            sim.reader()
                .held_effect_boxes(1, When::OnDeletion)
                .iter()
                .all(|r| r.source != "T-TIMED")
        );
        assert!(
            sim.reader()
                .held_effect_boxes(1, When::EndOfAttack)
                .iter()
                .all(|r| r.source != "T-TIMED")
        );
    }

    #[test]
    fn added_timing_covers_each_owned_surface_once_without_merging_equal_copies() {
        const fn effect(active_at: ActiveAt) -> Effect {
            Effect::new(
                When::OnDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::test_from_active_at(active_at),
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            },
                        ]))
                    },
                },
            )
        }
        static DONOR: CardDef = CardDef {
            number: "T-DONOR",
            name: "T-DONOR",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            level: CardNumber::new(3),
            effects: &[
                effect(ActiveAt::Top),
                effect(ActiveAt::Inherited),
                effect(ActiveAt::Link),
                effect(ActiveAt::Granted),
            ],
            ..CardDef::EMPTY
        };
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "T-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            level: CardNumber::new(4),
            effects: &[effect(ActiveAt::Top)],
            effect_acquisitions: &[EffectAcquisition {
                turn: TurnScope::Unmarked,
                subset: EffectSubset::Upper,
                active_at: ActiveAt::Top,
                donors: EffectDonors::Names(AbsorbedNames::Exact(&["T-DONOR"])),
            }],
            ..CardDef::EMPTY
        };
        static RETIMER: CardDef = CardDef {
            number: "T-RETIMER",
            name: "T-RETIMER",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            level: CardNumber::new(3),
            effects: &[effect(ActiveAt::Granted)],
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourOther,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![
                        Modifier::AddTiming {
                            from: When::OnDeletion,
                            added: When::EndOfAttack,
                        },
                        Modifier::AddTiming {
                            from: When::OnDeletion,
                            added: When::EndOfAttack,
                        },
                    ]
                }),
            }],
            granted_board_effects: &[BoardEffectGrant {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                side: GrantSide::YourOther,
                recipient: |_| true,
                grant_effect_idx: 0,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&DONOR, &HOST, &RETIMER]);
        let mut game = board(&["T-DONOR", "T-DONOR", "T-HOST"]);
        game.memory = 0;
        game.players[0].battle[0].links.push("T-DONOR".into());
        game.players[0].battle[0].installed.push(Installed {
            display_origin: None,
            id: 0,
            granter: Some(0),
            granted_source: None,
            source: "T-DONOR".into(),
            effect_idx: 3,
            expires: crate::DurationData::Permanent,
        });
        game.players[0].battle.push(instance(2, &["T-RETIMER"]));
        game.timed_auras.push(
            serde_json::from_value(serde_json::json!({
                "id": 0, "controller": 0, "color": null, "trait_contains": null,
                "effect": ["T-DONOR", 3], "until": "Permanent"
            }))
            .unwrap(),
        );
        let mut sim = Sim::new(&mut game, &reg, &[]);
        sim.emit_trigger(crate::LiveEvent::AttackEnded { attacker: 1 }, 0)
            .unwrap();
        let pending = std::mem::take(&mut sim.game.pending);
        assert_eq!(pending.len(), 9);
        for pe in &pending {
            sim.run_effect(pe).unwrap();
        }
        assert_eq!(
            sim.game.memory, 9,
            "each physical copy and grant spends its own allowance"
        );
        for pe in &pending {
            sim.run_effect(pe).unwrap();
        }
        assert_eq!(
            sim.game.memory, 9,
            "duplicate added timings create no second allowance"
        );
        assert!(
            sim.reader()
                .held_effect_boxes(1, When::OnDeletion)
                .is_empty()
        );
    }

    #[test]
    fn losing_the_named_under_card_or_turn_window_cancels_the_added_timing() {
        let reg = registry(&["BT16-015", "BT9-109", "BT16-011"]);
        for lose_turn in [false, true] {
            let mut game = board(&["BT16-011", "BT9-109", "BT16-015"]);
            game.players[1].security.push("BT9-109".into());
            let mut sim = Sim::new(&mut game, &reg, &[]);
            sim.emit_trigger(crate::LiveEvent::AttackEnded { attacker: 1 }, 0)
                .unwrap();
            let pending = sim
                .game
                .pending
                .iter()
                .find(|p| p.source == "BT16-011")
                .unwrap()
                .clone();
            if lose_turn {
                sim.game.turn = 1;
            } else {
                sim.game.players[0].battle[0].stack.remove(1);
            }
            sim.run_effect(&pending).unwrap();
            assert_eq!(sim.game.players[1].security.len(), 1);
        }
    }
}

#[cfg(test)]
mod observer_scope_tests {
    use crate::*;

    static FILLER: CardDef = CardDef {
        number: "T-OBSERVER-FILLER",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-OBSERVER-TAMER",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::WhenYouDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 6,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn a_self_play_digivolve_box_does_not_observe_another_play() {
        for number in ["BT10-075", "BT10-082", "BT11-030", "BT11-085"] {
            let card = crate::cards::card(number).unwrap();
            let reg = Registry::new(vec![card, &FILLER]);
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 5;
            game.next_iid = 20;
            game.players[0]
                .battle
                .push(Instance::new(1, vec![FILLER.number.into(), number.into()]));
            game.players[1]
                .battle
                .push(Instance::new(2, vec![FILLER.number.into()]));
            game.players[0].hand = vec![FILLER.number.into(), FILLER.number.into()];
            game.players[0].deck = vec![FILLER.number.into(); 5];
            let mut engine = Engine::new(game, &reg);
            assert_eq!(
                engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::Idle,
                "{number}"
            );
            assert_eq!(engine.committed().players[0].deck.len(), 5, "{number}");
            assert_eq!(engine.committed().players[1].battle.len(), 1, "{number}");
            assert_eq!(engine.committed().players[0].battle.len(), 2, "{number}");
        }
    }

    #[test]
    fn a_tamer_requirement_does_not_trigger_its_own_inherited_digimon_observer() {
        let reg = Registry::new(vec![
            crate::cards::card("BT18-011").unwrap(),
            &TAMER,
            &FILLER,
        ]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.next_iid = 20;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![TAMER.number.into()]));
        game.players[0].hand = vec!["BT18-011".into()];
        game.players[0].deck = vec![FILLER.number.into(); 5];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().unwrap().prompt.intent,
            PickIntent::DigivolveCost
        );
        assert_eq!(engine.answer_choice(Answer::Number(0)), StepResult::Idle);
        assert_eq!(engine.committed().memory, 3);
        assert_eq!(engine.committed().players[0].deck.len(), 4);
    }
}

#[cfg(test)]
mod declared_turn_boundary_tests {
    use super::*;
    use crate::sim::turn_scoped_arrival_triggers_tests::{BREED_YOUR, TRASH_YOUR};
    fn pending(source: &CardDef, owner: Pid) -> PendingEffect {
        PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: None,
            sequence: 0,
            iid: None,
            source: source.number.into(),
            effect_idx: 0,
            controller: owner,
            event: Event::HandTrashedByEffect {
                player: owner,
                cards: vec![],
            },
            generation: 0,
            owned_scan: false,
            added_timing: None,
            granter: None,
            granted_source: None,
            anchor: Some(ZoneAnchor::Trash { owner, ix: 0 }),
            kind: PendingKind::Effect,
        }
    }
    #[test]
    fn declared_turn_collector_filters_both_trash_and_subject_keyed_breeding_sources() {
        let registry = Registry::new(vec![&TRASH_YOUR, &BREED_YOUR]);
        for owner in 0..2 {
            for turn in 0..2 {
                let mut g = Game::new();
                g.turn = turn;
                g.players[owner].trash.push(TRASH_YOUR.number.into());
                g.players[owner]
                    .breeding
                    .push(Instance::new(1, vec![BREED_YOUR.number.into()]));
                let reader = Reader::new(&g, &registry);
                let all =
                    reader.collect_timing_responders(When::WhenPlayed, None, Category::Trigger);
                assert_eq!(all.len(), if owner == turn { 2 } else { 0 });
                let breeding =
                    reader.collect_timing_responders(When::WhenPlayed, Some(1), Category::Trigger);
                assert_eq!(breeding.len(), usize::from(owner == turn));
            }
        }
    }
    #[test]
    fn declared_turn_pending_availability_rejects_a_stale_off_field_window() {
        let registry = Registry::new(vec![&TRASH_YOUR]);
        for owner in 0..2 {
            for turn in 0..2 {
                let mut g = Game::new();
                g.turn = turn;
                g.players[owner].trash.push(TRASH_YOUR.number.into());
                let reader = Reader::new(&g, &registry);
                let p = pending(&TRASH_YOUR, owner);
                assert_eq!(
                    reader.pending_still_owned(&p, &TRASH_YOUR.effects[0]),
                    owner == turn
                );
            }
        }
    }
    static TRIGGER_GUARD: CardDef = CardDef {
        number: "T591-TRIGGER-GUARD",
        effects: &[Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Trash,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    assert_eq!(
                        ctx.game.turn(),
                        ctx.controller,
                        "inactive trigger callback ran"
                    );
                    true
                })),
                run: |_| Ok(OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn declared_turn_queue_checks_before_calling_a_trigger_condition() {
        let registry = Registry::new(vec![&TRIGGER_GUARD]);
        for owner in 0..2 {
            for turn in 0..2 {
                let mut g = Game::new();
                g.turn = turn;
                g.players[owner].trash.push(TRIGGER_GUARD.number.into());
                let mut sim = Sim::new(&mut g, &registry, &[]);
                let mut p = pending(&TRIGGER_GUARD, owner);
                p.origin = Some(EffectOrigin::Card(
                    sim.game.players[owner].trash[0].identity,
                ));
                sim.queue_pending(p).unwrap();
                assert_eq!(sim.game.pending.len(), usize::from(owner == turn));
                assert_eq!(sim.take_fault(), None);
            }
        }
    }
    #[test]
    fn declared_turn_probe_checks_before_calling_an_activation_condition() {
        static SOURCE: CardDef = CardDef {
            number: "T591-PROBE-GUARD",
            effects: &[Effect::new(
                When::WhenPlayed,
                EffectBox {
                    turn: TurnScope::YourTurn,
                    active_at: EffectLocation::Trash,
                    uses_per_turn: 1,
                    condition: Some(EffectCondition::AtActivation(|ctx| {
                        assert_eq!(
                            ctx.game.turn(),
                            ctx.controller,
                            "inactive probe condition ran"
                        );
                        true
                    })),
                    run: |_| {
                        Ok(OutcomeData::Sequence(vec![OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SOURCE]);
        for owner in 0..2 {
            for turn in 0..2 {
                let mut g = Game::new();
                g.turn = turn;
                let site = RunSite::new(
                    &SOURCE.effects[0],
                    None,
                    Some(SOURCE.number.into()),
                    owner,
                    Event::PhaseStarted(Phase::Main),
                );
                let sim = Sim::new(&mut g, &registry, &[]);
                let verdict = EffectProbe::decision(&sim, owner, None).immediate_from(site, None);
                assert_eq!(verdict.is_proven_dead(), owner != turn);
                assert!(sim.game.pending.is_empty());
            }
        }
    }
    #[test]
    fn declared_turn_direct_execution_cannot_record_or_spend_an_inactive_box() {
        let registry = Registry::new(vec![&TRASH_YOUR]);
        for owner in 0..2 {
            for turn in 0..2 {
                let mut g = Game::new();
                g.turn = turn;
                g.players[owner].trash.push(TRASH_YOUR.number.into());
                g.ensure_card_ids();
                let mut p = pending(&TRASH_YOUR, owner);
                p.origin = Some(EffectOrigin::Card(g.players[owner].trash[0].identity));
                let site = RunSite::pending(&TRASH_YOUR.effects[0], &p, &g);
                let mut sim = Sim::new(&mut g, &registry, &[]);
                let (_, activated) = sim
                    .run_activated_at(
                        &site,
                        Some(true),
                        Activation::Pending {
                            pending: &p,
                            declared: true,
                            inline: false,
                        },
                        EffectSource::effect(TRASH_YOUR.number, BoxIdx::Effect(0)),
                    )
                    .unwrap();
                assert_eq!(activated, owner == turn);
                assert_eq!(
                    sim.game
                        .used_counts
                        .values()
                        .map(|count| usize::from(*count))
                        .sum::<usize>(),
                    usize::from(owner == turn)
                );
                assert_eq!(
                    sim.events
                        .iter()
                        .filter(|event| matches!(event, ClientEvent::EffectActivated { .. }))
                        .count(),
                    usize::from(owner == turn)
                );
            }
        }
    }
}
