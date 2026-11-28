//! [`RandomBot`] (easy) — a uniformly-random legal choice.

use engine_core::{Action, Registry};

use crate::answer::construct_decision_answer;
use crate::brain::{BotBrain, BotChoice, BotInput};
use crate::rng::SplitMix64;

/// Easy difficulty: picks a random legal action and a baseline legal answer. Plays a whole
/// game without panicking but with weak strategy — useful as a smoke opponent and as the
/// engine fuzz driver (random self-play exercises every reachable decision).
pub struct RandomBot;

impl BotBrain for RandomBot {
    fn decide(
        &self,
        input: BotInput<'_>,
        _registry: &Registry,
        rng: &mut SplitMix64,
    ) -> Option<BotChoice> {
        match input {
            BotInput::Act { legal, .. } => {
                if legal.is_empty() {
                    return None;
                }
                let i = weighted_index(legal, rng);
                legal.get(i).cloned().map(BotChoice::Act)
            }
            BotInput::Answer { decision, .. } => {
                construct_decision_answer(decision, rng, None).map(BotChoice::Answer)
            }
        }
    }
}

/// Pick an index, de-weighting turn-yielding actions (Pass / phase advance) so a random game
/// makes real plays instead of instantly ending the turn.
fn weighted_index(legal: &[Action], rng: &mut SplitMix64) -> usize {
    let weight = |a: &Action| match a {
        Action::Pass | Action::AdvancePhase => 1u64,
        _ => 3,
    };
    let total: u64 = legal.iter().map(weight).sum();
    if total == 0 {
        return 0;
    }
    let mut r = rng.next_u64() % total;
    for (i, a) in legal.iter().enumerate() {
        let w = weight(a);
        if r < w {
            return i;
        }
        r -= w;
    }
    0
}
