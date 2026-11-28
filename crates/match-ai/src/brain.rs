//! The [`BotBrain`] trait and its I/O shapes.
//!
//! A brain faces exactly two situations and returns a **guaranteed-legal** choice for each,
//! **never panicking** (it returns `None` when no legal choice exists). It decides from a
//! masked [`PlayerView`] only — see the crate-level fairness note.

use engine_core::{Action, Answer, Continuation, Decision, PlayerView, Registry};

use crate::rng::SplitMix64;

/// What a brain is asked to decide. `view` is always the deciding seat's own masked view.
#[derive(Clone, Copy)]
pub enum BotInput<'a> {
    /// It is the bot's turn with no decision pending: pick one of `legal`.
    Act {
        view: &'a PlayerView,
        legal: &'a [Action],
    },
    /// The bot is the pending decision's `chooser`: answer it.
    Answer {
        view: &'a PlayerView,
        decision: &'a Decision,
    },
}

/// A brain's output, mirroring the two [`BotInput`] situations.
#[derive(Debug)]
pub enum BotChoice {
    Act(Action),
    Answer(Answer),
}

/// A policy for one automatic response; search policies own its work/time budgets.
/// Randomness is supplied by the caller.
pub trait BotBrain: Send + Sync {
    /// Returns the chosen action/answer, or `None` when this situation admits no legal choice
    /// (empty legal set, or an unsatisfiable decision). The caller (auto-drive) treats `None`
    /// as "stop and hand control back" — it never panics.
    fn decide(
        &self,
        input: BotInput<'_>,
        registry: &Registry,
        rng: &mut SplitMix64,
    ) -> Option<BotChoice>;

    /// Like [`BotBrain::decide`], with the live engine [`Continuation`] available for brains
    /// that SIMULATE (`SearchBot`). The default ignores it, so the view-only brains
    /// stay pure pickers and every existing implementation keeps compiling unchanged.
    /// Fairness: the continuation carries hidden information — a simulating brain must
    /// re-shuffle it first (see `determinize`), never read it raw.
    fn decide_with_cont(
        &self,
        input: BotInput<'_>,
        cont: Option<&Continuation>,
        registry: &Registry,
        rng: &mut SplitMix64,
    ) -> Option<BotChoice> {
        let _ = cont;
        self.decide(input, registry, rng)
    }
}
