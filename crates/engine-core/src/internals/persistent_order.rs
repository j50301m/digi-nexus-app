//! Source start times and active recipient conditions.

use super::state::EffectOrigin;
use crate::Iid;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct PersistentSource {
    pub origin: EffectOrigin,
    pub host: Iid,
    pub index: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct PersistentRecipient {
    pub source: PersistentSource,
    pub recipient: Iid,
}

#[derive(Default)]
pub(super) struct PersistentObservations {
    pub sources: Vec<(PersistentSource, Option<bool>)>,
    pub conditions: Vec<(PersistentRecipient, Option<bool>)>,
    // None is an unknown observation; Some(None) is a verified inactive contribution.
    pub counts: Vec<(PersistentRecipient, Option<Option<usize>>)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct PersistentOrder {
    epoch: u64,
    active: Vec<(PersistentSource, u64)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    conditions: Vec<PersistentRecipient>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    counts: Vec<(PersistentRecipient, usize)>,
    // Preview-local uncertainty is re-derived on replay, never part of a saved match.
    #[serde(skip)]
    unknown: Vec<PersistentSource>,
}

impl PersistentOrder {
    /// Unknown preview reads taint history without interrupting unrelated processing.
    pub fn observe(&mut self, observations: PersistentObservations) {
        let PersistentObservations {
            sources,
            conditions,
            counts,
        } = observations;
        self.counts.retain(|(recipient, _)| {
            counts
                .iter()
                .any(|(known, value)| known == recipient && *value != Some(None))
        });
        for (recipient, value) in counts {
            if let Some(Some(value)) = value {
                if let Some((_, previous)) = self
                    .counts
                    .iter_mut()
                    .find(|(known, _)| *known == recipient)
                {
                    *previous = value;
                } else {
                    self.counts.push((recipient, value));
                }
            }
        }
        self.conditions.retain(|recipient| {
            conditions
                .iter()
                .any(|(known, active)| known == recipient && *active != Some(false))
        });
        for (recipient, active) in conditions {
            if active == Some(true) && !self.conditions.contains(&recipient) {
                self.conditions.push(recipient);
            }
        }
        self.active.retain(|(source, _)| {
            sources
                .iter()
                .any(|(s, active)| s == source && *active != Some(false))
        });
        self.unknown.retain(|source| {
            sources
                .iter()
                .any(|(s, active)| s == source && *active != Some(false))
        });
        let mut new = Vec::new();
        for (source, active) in sources {
            match active {
                Some(true) if !self.active.iter().any(|(s, _)| *s == source) => new.push(source),
                None if !self.unknown.contains(&source) => self.unknown.push(source),
                _ => {}
            }
        }
        if !new.is_empty() {
            self.epoch = self.epoch.saturating_add(1);
            self.active
                .extend(new.into_iter().map(|source| (source, self.epoch)));
        }
    }

    pub fn condition_active(&self, source: PersistentSource, recipient: Iid) -> bool {
        self.conditions
            .contains(&PersistentRecipient { source, recipient })
    }

    pub fn count(&self, source: PersistentSource, recipient: Iid) -> Option<usize> {
        self.counts
            .iter()
            .find(|(known, _)| known.source == source && known.recipient == recipient)
            .map(|(_, value)| *value)
    }

    pub fn started(&self, origin: EffectOrigin, host: Iid, index: usize) -> u64 {
        let source = PersistentSource {
            origin,
            host,
            index,
        };
        self.active
            .iter()
            .find(|(known, _)| *known == source)
            .map_or(self.epoch.saturating_add(1), |(_, started)| *started)
    }

    pub(crate) fn normalize_for_cycle(&mut self, reserve: u64) -> Option<()> {
        if !self.unknown.is_empty()
            || self.epoch >= u64::MAX.saturating_sub(reserve)
            || self.active.iter().any(|(_, start)| *start > self.epoch)
        {
            return None;
        }
        let mut starts = self
            .active
            .iter()
            .map(|(_, start)| *start)
            .chain(std::iter::once(self.epoch))
            .collect::<Vec<_>>();
        starts.sort_unstable();
        starts.dedup();
        for (_, start) in &mut self.active {
            *start = u64::try_from(starts.binary_search(start).ok()?).ok()?;
        }
        self.epoch = u64::try_from(starts.binary_search(&self.epoch).ok()?).ok()?;
        Some(())
    }

    pub fn uncertain(&self, origin: EffectOrigin, host: Iid, index: usize) -> bool {
        self.unknown.contains(&PersistentSource {
            origin,
            host,
            index,
        })
    }
}

impl crate::internals::loop_references::LoopReferences for PersistentSource {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            origin,
            host,
            index: _,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(origin, mapper)?;
        *host = mapper.instance(*host)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for PersistentRecipient {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self { source, recipient } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(source, mapper)?;
        *recipient = mapper.instance(*recipient)?;
        Ok(())
    }
}

impl crate::internals::loop_references::LoopReferences for PersistentOrder {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            epoch: _,
            active,
            conditions,
            counts,
            unknown,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(active, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(conditions, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(counts, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(unknown, mapper)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn source(index: usize) -> PersistentSource {
        PersistentSource {
            origin: EffectOrigin::Granted { host: 1, id: 1 },
            host: 1,
            index,
        }
    }
    #[test]
    fn cycle_normalization_preserves_start_ties_order_and_new_source_priority() {
        let mut first = PersistentOrder {
            epoch: 80,
            active: vec![(source(0), 15), (source(1), 15), (source(2), 70)],
            ..PersistentOrder::default()
        };
        let mut shifted = PersistentOrder {
            epoch: 200,
            active: vec![(source(0), 100), (source(1), 100), (source(2), 150)],
            ..PersistentOrder::default()
        };
        assert_eq!(first.normalize_for_cycle(4096), Some(()));
        assert_eq!(shifted.normalize_for_cycle(4096), Some(()));
        assert_eq!(first, shifted);
        let start = |order: &PersistentOrder, index| order.started(source(index).origin, 1, index);
        assert_eq!(start(&first, 0), start(&first, 1));
        assert!(start(&first, 1) < start(&first, 2));
        assert!(start(&first, 2) < start(&first, 3));
        first.observe(PersistentObservations {
            sources: vec![
                (source(0), Some(true)),
                (source(1), Some(true)),
                (source(2), Some(true)),
                (source(3), Some(true)),
            ],
            ..PersistentObservations::default()
        });
        assert!(start(&first, 2) < start(&first, 3));
        let mut reversed = PersistentOrder {
            epoch: 80,
            active: vec![(source(0), 70), (source(1), 70), (source(2), 15)],
            ..PersistentOrder::default()
        };
        assert_eq!(reversed.normalize_for_cycle(4096), Some(()));
        assert!(start(&reversed, 0) > start(&reversed, 2));
        assert_ne!(reversed.active, shifted.active);
    }
    #[test]
    fn exhaustion_and_future_start_times_cannot_certify_a_repeat() {
        let mut exhausted = PersistentOrder {
            epoch: u64::MAX - 1,
            ..PersistentOrder::default()
        };
        assert!(exhausted.normalize_for_cycle(4096).is_none());
        let mut future = PersistentOrder {
            epoch: 1,
            active: vec![(source(0), 3)],
            ..PersistentOrder::default()
        };
        assert!(future.normalize_for_cycle(4096).is_none());
    }
}
