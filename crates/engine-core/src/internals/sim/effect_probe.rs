//! Shallow effect evaluation for activation, candidate retention and row hints.
use super::*;
use crate::state::{PendingEffect, ProbeReads};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::internals) enum ProbeVerdict {
    Dead,
    /// Known opening work or another question, not proof every op will succeed.
    Live,
    /// A known nonempty first cost batch; payability is checked during execution.
    LivePaid,
    /// Condition or run tried to read information unknown to the chooser.
    Unknown,
}

impl ProbeVerdict {
    pub(in crate::internals) fn from_run<I: crate::IdentityFamily>(
        outcome: RunResultData<I>,
    ) -> Self {
        match outcome {
            // A free replacement still acts; empty Paid costs mean the cost cannot be paid.
            Err(_) | Ok(OutcomeData::Prevent(_)) => ProbeVerdict::Live,
            Ok(OutcomeData::Nothing) => ProbeVerdict::Dead,
            Ok(OutcomeData::Sequence(ops)) | Ok(OutcomeData::ThenSequence { ops, .. }) => {
                if ops.is_empty() {
                    ProbeVerdict::Dead
                } else {
                    ProbeVerdict::Live
                }
            }
            Ok(OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. })) => {
                if cost.is_empty() {
                    ProbeVerdict::Dead
                } else {
                    ProbeVerdict::LivePaid
                }
            }
        }
    }

    /// Unknown is not proof that a choice can be suppressed or marked inert.
    pub(super) fn is_proven_dead(self) -> bool {
        self == Self::Dead
    }
}

enum Observation<'a> {
    Fresh,
    // Warning replay owns arming and the historical answer cursor, including no observer.
    Replay(Option<&'a ProbeReads>),
}

pub(super) struct EffectProbe<'s, 'g> {
    sim: &'s Sim<'g>,
    chooser: Pid,
    observation: Observation<'s>,
}

impl<'s, 'g> EffectProbe<'s, 'g> {
    pub(super) fn decision(
        sim: &'s Sim<'g>,
        chooser: Pid,
        warning_reads: Option<&'s ProbeReads>,
    ) -> Self {
        Self {
            sim,
            chooser,
            observation: if sim.probe.is_some() {
                Observation::Replay(warning_reads)
            } else {
                Observation::Fresh
            },
        }
    }

    pub(super) fn row(sim: &'s Sim<'g>, chooser: Pid) -> Self {
        Self {
            sim,
            chooser,
            observation: Observation::Fresh,
        }
    }

    pub(super) fn pending(&self, pe: &PendingEffect) -> ProbeVerdict {
        if matches!(
            pe.kind,
            PendingKind::Processing
                | PendingKind::Piercing { .. }
                | PendingKind::Retaliation { .. }
                | PendingKind::Vortex { .. }
                | PendingKind::Overclock { .. }
                | PendingKind::Execute { .. }
                | PendingKind::Engage { .. }
                | PendingKind::Alliance { .. }
                | PendingKind::Raid { .. }
        ) {
            // These keywords depend on later processing or target immunity. The shallow
            // probe must not restart an unobserved modifier read to predict that outcome.
            return ProbeVerdict::Unknown;
        }
        if pe.kind != PendingKind::Effect {
            return match pe.anchor {
                Some(ZoneAnchor::Trash { .. }) => ProbeVerdict::Live,
                _ => ProbeVerdict::Dead,
            };
        }
        self.inspect_pending(pe, Some(true), Effect::probe)
            .unwrap_or(Some(ProbeVerdict::Unknown))
            .unwrap_or(ProbeVerdict::Dead)
    }

    pub(super) fn can_leave_ineffective_pending_unselected(&self, pe: &PendingEffect) -> bool {
        #[cfg(test)]
        let _quiet = crate::trace::suppress();
        pe.kind == PendingKind::Effect
            && self
                .inspect_pending(pe, None, Effect::can_leave_ineffective_pending_unselected)
                .is_some_and(|result| result.unwrap_or(true))
    }

    fn inspect_pending<T>(
        &self,
        pe: &PendingEffect,
        gate: Option<bool>,
        inspect: impl FnOnce(&Effect, &ActivationCtx<'_>) -> T,
    ) -> Option<Option<T>> {
        let Some(eff) = self.sim.resolve(&pe.source, pe.effect_idx) else {
            return Some(None);
        };
        self.inspect(
            RunSite::pending(eff, pe, self.sim.game),
            Some(EffectSource::pending(
                pe,
                eff,
                Board::full(self.sim.game, self.sim.game.turn),
                self.sim.registry,
            )),
            gate,
            inspect,
        )
    }

    #[cfg(test)]
    pub(super) fn immediate(&self, site: RunSite) -> ProbeVerdict {
        self.immediate_from(site, None)
    }

    pub(super) fn immediate_from(
        &self,
        site: RunSite,
        rules_source: Option<EffectSource<'_>>,
    ) -> ProbeVerdict {
        self.inspect(site, rules_source, Some(true), Effect::probe)
            .unwrap_or(Some(ProbeVerdict::Unknown))
            .unwrap_or(ProbeVerdict::Dead)
    }

    // Outer None means the required information was unavailable. Inner None means the
    // condition was known to fail.
    fn inspect<T>(
        &self,
        site: RunSite,
        rules_source: Option<EffectSource<'_>>,
        gate: Option<bool>,
        inspect: impl FnOnce(&Effect, &ActivationCtx<'_>) -> T,
    ) -> Option<Option<T>> {
        if !crate::state::turn_scope_active(self.sim.game.turn, site.controller, site.eff.turn) {
            return Some(None);
        }
        // Real candidates are independent; warning replay retains its shared stop.
        let local = ProbeReads::new(self.chooser, 0, 0, true);
        let reads = match self.observation {
            Observation::Fresh => Some(&local),
            Observation::Replay(reads) => reads,
        };
        let source = self.sim.run_display_source(&site, false);
        let printed_on = self.sim.run_printed_on(&site);
        let security_slot = self.sim.run_security_slot(&site);
        let hand_index = self.sim.run_hand_index(&site);
        let source_anchor = self.sim.run_deletion_source(&site);
        let failure = std::cell::Cell::new(None);
        let ctx = Ctx::new(
            &*self.sim.game,
            self.sim.registry,
            site.self_iid,
            source,
            site.controller,
            site.event,
            site.eff.when,
            printed_on,
            security_slot,
            hand_index,
            &[],
            0,
        )
        .with_rules_source(rules_source.map(|source| source.with_registered_box(self.sim.registry)))
        .with_deletion_source(source_anchor)
        .with_gate_preanswer(gate)
        .with_probe_reads(reads)
        .with_read_fault(Some(&failure));
        let condition = site
            .eff
            .condition
            .is_none_or(|condition| condition.at_activation(&ctx));
        if failure.get().is_some() || reads.is_some_and(|reads| reads.stopped.get()) {
            return None;
        }
        if !condition {
            return Some(None);
        }
        let ctx = ActivationCtx::new(ctx);
        let outcome = inspect(site.eff, &ctx);
        if failure.get().is_some() || reads.is_some_and(|reads| reads.stopped.get()) {
            return None;
        }
        Some(Some(outcome))
    }
}
