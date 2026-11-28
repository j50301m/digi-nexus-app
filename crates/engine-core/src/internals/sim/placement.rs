//! Bind lifecycle arrivals to their explicit processing cause and deliver one batch.
use super::*;

impl Sim<'_> {
    pub(super) fn apply_with_placements<T>(
        &mut self,
        cause: PlacementCause,
        generation: u32,
        apply: impl FnOnce(&mut Self) -> Result<T, NeedDecision>,
    ) -> Result<T, NeedDecision> {
        let start = self.game.placements.len();
        let result = apply(self)?;
        self.publish_placements(start, cause, generation)?;
        Ok(result)
    }

    pub(super) fn take_placements(
        &mut self,
        start: usize,
        cause: PlacementCause,
    ) -> Vec<CardPlacement> {
        if start >= self.game.placements.len() {
            return Vec::new();
        }
        self.game
            .placements
            .split_off(start)
            .into_iter()
            .map(|raw| CardPlacement::finish(raw, cause.clone()))
            .collect()
    }

    pub(super) fn emit_placements(
        &mut self,
        members: Vec<CardPlacement>,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if !members.is_empty() {
            self.emit_trigger(Event::CardsPlaced { members }, generation)?;
        }
        Ok(())
    }

    pub(super) fn publish_placements(
        &mut self,
        start: usize,
        cause: PlacementCause,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        let members = self.take_placements(start, cause);
        self.emit_placements(members, generation)
    }
}
