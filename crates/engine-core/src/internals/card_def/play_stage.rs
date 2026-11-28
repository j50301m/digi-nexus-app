use super::*;
use crate::cards::prelude::{Op, Outcome, PaidContinuation, PendingReplacement, Replace};

/// A WouldBePlayed program that moves face-up materials from under the payer's Tamers.
/// Predicates only filter printed card facts. They cannot choose operations, amounts,
/// read a hidden zone, or change who answers the material question.
pub struct UnderTamerStage {
    pub clause: CostClauseId,
    pub turn: TurnScope,
    pub played: fn(LiveCard<'_>) -> bool,
    pub material: fn(LiveCard<'_>) -> bool,
    pub max: u8,
    pub reduction_per_card: i32,
    pub prompt: &'static PromptRef,
}

impl UnderTamerStage {
    pub(super) fn run(&self, ctx: &Ctx) -> RunResult {
        let Some((player, card)) = ctx.event.single_play() else {
            return Ok(Outcome::Nothing);
        };
        if *player != ctx.controller
            || !crate::state::turn_scope_active(ctx.game.turn(), ctx.controller, self.turn)
            || !ctx
                .registry
                .raw()
                .get(card)
                .is_some_and(|card| (self.played)(LiveCard::loose(card)))
        {
            return Ok(Outcome::Nothing);
        }
        let mut candidates = Vec::new();
        for host in ctx.game.battle(*player) {
            if !ctx
                .game
                .live_top(ctx.registry.raw(), &host.iid())
                .is_some_and(|c| c.is_tamer())
            {
                continue;
            }
            for (index, card) in host.under_cards(ctx.registry.raw()) {
                if (self.material)(card) {
                    candidates.push(((host.iid(), index), card.definition().number.to_string()));
                }
            }
        }
        if candidates.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let sources = ctx.for_ordered_placement(
            ctx.choose_under_locations_prompt(
                &candidates
                    .iter()
                    .map(|(source, _)| source.clone())
                    .collect::<Vec<_>>(),
                (0, candidates.len().min(usize::from(self.max)) as u8),
                self.prompt,
            ),
            &[],
        )?;
        if sources.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let per_card = self.reduction_per_card;
        let requirements = PaymentRequirements::at_least(1);
        Ok(Outcome::PaidSequence(PaidContinuation {
            cost: vec![Op::StagePlayUnderTamerCards {
                order: PlacementOrder::Selected,
                player: *player,
                sources,
            }],
            requirements: requirements.clone(),
            failure: PaymentFailure::Stop,
            then: Box::new(move |_, applied| {
                if !requirements.met(applied) {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Prevent(PendingReplacement {
                    cost_sequence: vec![],
                    replace: Replace::ReducePlayCost(
                        per_card.saturating_mul(applied.count(0) as i32),
                    ),
                }))
            }),
        }))
    }
}
