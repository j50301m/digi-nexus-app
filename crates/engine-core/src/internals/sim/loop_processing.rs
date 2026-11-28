//! The continuation of a complete rule sweep or pending-effect processing.

use super::{NeedDecision, Pid, Sim};

pub(super) type PendingOrder = (u32, Pid, Vec<u64>);

#[derive(Clone, serde::Serialize)]
pub(super) struct ProcessingResume {
    pub after: Option<u64>,
    pub stage: ProcessingStage,
    pub order: Option<PendingOrder>,
}

#[derive(Clone, Copy, serde::Serialize)]
pub(super) enum ProcessingStage {
    PrepareRules { generation: u32 },
    Rules { generation: u32 },
    PreparePending,
    Pending,
}

impl ProcessingResume {
    pub fn pending(after: Option<u64>) -> Self {
        Self {
            after,
            stage: ProcessingStage::Pending,
            order: None,
        }
    }

    pub fn generations(&self) -> impl Iterator<Item = u32> {
        let rule = match self.stage {
            ProcessingStage::PrepareRules { generation }
            | ProcessingStage::Rules { generation } => Some(generation),
            ProcessingStage::PreparePending | ProcessingStage::Pending => None,
        };
        rule.into_iter()
            .chain(self.order.as_ref().map(|(generation, _, _)| *generation))
    }
}

impl Sim<'_> {
    pub(super) fn observe_processing(
        &mut self,
        resume: &ProcessingResume,
        checked: Option<&mut super::security::CheckedSecurity<'_>>,
        advanced: bool,
        observe: bool,
        cycle: &mut super::loops::CompulsoryCycle,
        optional: &mut super::loop_procedure::OptionalCycle,
    ) -> Result<bool, NeedDecision> {
        let eligible = observe
            && self.closed_processing_boundary()
            && (matches!(resume.stage, ProcessingStage::Rules { .. }) || resume.order.is_none());
        if eligible
            && advanced
            && self
                .probe
                .as_ref()
                .is_some_and(|probe| probe.loop_cycle.is_some())
            && let Some(state) =
                super::loops::processing_checkpoint_at(self, resume, checked.as_deref())
            && let Some(cycle) = self
                .probe
                .as_mut()
                .and_then(|probe| probe.loop_cycle.as_mut())
            && matches!(cycle.target.close(&state), Ok(Some(_)))
        {
            cycle.returned = true;
            return Ok(true);
        }
        if let Some(cycle) = self
            .probe
            .as_mut()
            .and_then(|probe| probe.loop_cycle.as_mut())
        {
            if cycle.budget.get() == 0 {
                cycle.exhausted = true;
                return Ok(true);
            }
            cycle.budget.set(cycle.budget.get().saturating_sub(1));
        }
        if !observe {
            return Ok(false);
        }
        let eligible = eligible && self.probe.is_none();
        let state = eligible
            .then(|| super::loops::processing_checkpoint_at(self, resume, checked.as_deref()))
            .flatten();
        // Cursor replacement preserves canonical naming because it is constant across candidates.
        let forced = state
            .as_ref()
            .and_then(|state| state.with_cursor(self.used).ok());
        let disposition = optional.handle(self, resume, checked, eligible, state)?;
        if matches!(
            disposition,
            super::loop_procedure::CycleDisposition::Finished
        ) {
            self.mark_settled();
            return Ok(true);
        }
        if cycle.repeated_state(self, eligible, forced) {
            if !self.game.stopped_loops.is_empty()
                && !matches!(
                    disposition,
                    super::loop_procedure::CycleDisposition::FreshRepeat
                )
            {
                self.fault
                    .set(Some(crate::EngineFault::PendingEffectsTooLong {
                        limit: super::loops::PENDING_STEPS_CAP,
                    }));
                return Ok(true);
            }
            self.game.result = Some(crate::GameResult::Draw);
            self.game.pending.clear();
            self.mark_settled();
            return Ok(true);
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_normal_processing_boundary_captures_once_for_both_loop_detectors() {
        let registry = crate::Registry::new(vec![]);
        let mut game = crate::Game::new();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let resume = ProcessingResume::pending(None);
        let mut cycle = super::super::loops::CompulsoryCycle::forced();
        let mut optional = super::super::loop_procedure::OptionalCycle::default();
        let (result, captures) = super::super::loop_certificate::capture_count::measure(|| {
            sim.observe_processing(&resume, None, true, true, &mut cycle, &mut optional)
        });
        assert!(!result.unwrap());
        assert_eq!(
            captures, 1,
            "normal processing must not build unused or duplicate certificates"
        );
    }
}
