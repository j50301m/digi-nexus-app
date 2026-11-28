//! `match-ai` — the **bot-opponent strategy subsystem**.
//!
//! A bot does NOT understand any card's text or memorise combos. The engine already
//! implements every card and hands us [`engine_core::legal_actions`] (what is playable now)
//! and [`engine_core::Decision`] (a pending choice, with its legal candidate set attached).
//! A brain's only job is **"which of these legal options to take"**.
//!
//! ## Fairness (structural)
//! Every [`BotBrain`] decides from a **masked [`engine_core::PlayerView`]** — its OWN seat's
//! view, with the opponent's hand / deck / face-down security already hidden. The view-only
//! brains never touch a raw `Game`; the simulating [`SearchBot`] receives the engine
//! [`engine_core::Continuation`] but **determinizes** it first (re-shuffles every zone its
//! seat cannot see into a random arrangement consistent with the masked view — see
//! `determinize`), so its lookahead cannot exploit real hidden state either.
//!
//! ## Determinism
//! Randomness flows through an explicit [`SplitMix64`] seeded by the caller (derived from the
//! match seed), with no global RNG. Fixed replay-count searches reproduce for a seed;
//! production also has a cooperative drive deadline, so a timed search can explore less
//! work on a slow host.
//!
//! ## Layers (shared foundation)
//! [`evaluate`] (board scorer) is the geometry all layers share:
//! - **[`RandomBot`]** (easy) — uniformly-random legal choices.
//! - **[`HeuristicBot`]** (medium) — generic TCG priorities over the masked view.
//! - **[`SearchBot`]** (hard) — Level-1 lookahead: determinize, simulate the bot's
//!   own turn (opponent in-turn choices minimise), score leaves with [`evaluate`].

mod answer;
mod brain;
mod config;
mod determinize;
mod evaluation;
mod heuristic;
mod random;
mod rng;
mod search;
mod sim;

#[cfg(test)]
mod performance_tests;
#[cfg(test)]
mod test_corpus;

pub use answer::{Scorer, construct_answer};
pub use brain::{BotBrain, BotChoice, BotInput};
pub use config::{Difficulty, make_brain};
pub use evaluation::evaluate;
pub use heuristic::HeuristicBot;
pub use random::RandomBot;
pub use rng::SplitMix64;
pub use search::SearchBot;

#[cfg(test)]
fn edit_players(game: &mut engine_core::Game, edit: impl FnOnce(&mut [engine_core::Player; 2])) {
    let mut players = game.players.clone();
    edit(&mut players);
    *game = std::mem::take(game).with_players(players);
}

#[cfg(test)]
mod tests {
    //! End-to-end driver tests: run a whole game with brains on both seats through the real
    //! engine (real ST1 cards), proving no panic, convergence to a winner, determinism, and
    //! that a brain only ever sees a masked view.
    use super::*;
    use engine_core::{
        Action, Deck, Engine, HandView, Pid, StepResult, card_registry, legal_actions, player_view,
    };

    fn deck() -> Deck {
        Deck {
            main: vec!["ST1-03".to_string(); 50],
            eggs: vec!["ST1-01".to_string(); 5],
        }
    }

    /// Drive a full game with `b0`/`b1` on the two seats. Returns `(winner, steps)`.
    /// `step_cap` bounds runaway loops (a brain that can't make progress). Brains are
    /// stepped through [`BotBrain::decide_with_cont`] with the live continuation — exactly
    /// what api's drive loop hands them — so a simulating brain gets its full path.
    fn play_out(seed: u64, b0: &dyn BotBrain, b1: &dyn BotBrain) -> (Option<Pid>, u32) {
        let reg = card_registry();
        let (mut engine, mut res) = Engine::begin(deck(), deck(), 0, seed, &reg);
        let mut steps = 0u32;
        loop {
            if engine.committed().result.is_some() {
                break;
            }
            if steps >= 5000 {
                break;
            }
            steps += 1;
            let cont = engine.snapshot();
            match res {
                StepResult::AwaitDecision => {
                    let decision = match engine.decision() {
                        Some(d) => d.clone(),
                        None => break,
                    };
                    let view = player_view(engine.game(), decision.chooser, &reg)
                        .expect("board query settles");
                    let brain: &dyn BotBrain = if decision.chooser == 0 { b0 } else { b1 };
                    let mut rng = SplitMix64::seeded(seed ^ (steps as u64).rotate_left(17));
                    match brain.decide_with_cont(
                        BotInput::Answer {
                            view: &view,
                            decision: &decision,
                        },
                        Some(&cont),
                        &reg,
                        &mut rng,
                    ) {
                        Some(BotChoice::Answer(a)) => res = engine.resume(a),
                        _ => break,
                    }
                }
                StepResult::Idle => {
                    let g = engine.committed();
                    let pid = g.turn;
                    let view = player_view(g, pid, &reg).expect("board query settles");
                    let legal = legal_actions(g, &reg).expect("board query settles");
                    let brain: &dyn BotBrain = if pid == 0 { b0 } else { b1 };
                    let mut rng = SplitMix64::seeded(seed ^ (steps as u64).rotate_left(33));
                    match brain.decide_with_cont(
                        BotInput::Act {
                            view: &view,
                            legal: &legal,
                        },
                        Some(&cont),
                        &reg,
                        &mut rng,
                    ) {
                        Some(BotChoice::Act(a)) => res = engine.act(a),
                        _ => break,
                    }
                }
                // A board the engine cannot resolve: stop this play-out rather than loop on an
                // action that will never commit.
                StepResult::Failed(_) => break,
            }
        }
        (engine.committed().winner(), steps)
    }

    #[test]
    fn random_self_play_never_panics_and_converges() {
        let mut decided = 0;
        for seed in 0..20u64 {
            let (winner, steps) = play_out(seed, &RandomBot, &RandomBot);
            assert!(steps < 5000, "seed {seed} hit the step cap without ending");
            if winner.is_some() {
                decided += 1;
            }
        }
        // Security/deck monotonically deplete, so a random game almost always resolves.
        assert!(
            decided >= 18,
            "only {decided}/20 random games produced a winner"
        );
    }

    #[test]
    fn heuristic_self_play_never_panics() {
        for seed in 0..10u64 {
            let (_winner, steps) = play_out(seed, &HeuristicBot, &HeuristicBot);
            assert!(steps < 5000, "seed {seed} hit the step cap");
        }
    }

    #[test]
    fn play_is_deterministic_for_a_seed() {
        // Same seed → identical winner + step count, twice. Different seeds differ at least once.
        let a = play_out(7, &RandomBot, &RandomBot);
        let b = play_out(7, &RandomBot, &RandomBot);
        assert_eq!(a, b, "same seed must reproduce bit-for-bit");
        let mut any_differ = false;
        for seed in 0..10u64 {
            if play_out(seed, &RandomBot, &RandomBot) != a {
                any_differ = true;
                break;
            }
        }
        assert!(
            any_differ,
            "different seeds should not all collapse to one game"
        );
    }

    #[test]
    fn heuristic_beats_random_more_often_than_not() {
        // A sanity check that the heuristic is not actively worse than random: over many seeds
        // the heuristic (seat 0) should win clearly more than it loses. Not a hard guarantee of
        // strength, just a regression guard against a broken evaluation.
        let mut h_wins = 0i32;
        let mut r_wins = 0i32;
        for seed in 0..30u64 {
            match play_out(seed, &HeuristicBot, &RandomBot).0 {
                Some(0) => h_wins += 1,
                Some(1) => r_wins += 1,
                _ => {}
            }
        }
        assert!(
            h_wins >= r_wins,
            "heuristic should not lose to random overall: {h_wins} vs {r_wins}"
        );
    }

    #[test]
    fn searchbot_selfplay_no_stall_and_deterministic() {
        // The hard bot through the SAME driver as everyone else, against real ST1 cards:
        // must terminate under the step cap (no busy-loop, no unanswered decision) and
        // reproduce bit-for-bit for a seed. Fresh bots per run — the drive budget is state.
        // NOTE: one brain spans the whole game here, so the drive-wide budget exhausts and
        // the tail runs on the heuristic fallback — production creates a fresh brain per
        // drive. This locks no-stall + determinism of that combined path; the search-path
        // behaviours are locked by the targeted tests in `search.rs`.
        for seed in 0..3u64 {
            let a = play_out(seed, &SearchBot::new(), &HeuristicBot);
            assert!(a.1 < 5000, "seed {seed} hit the step cap");
            let b = play_out(seed, &SearchBot::new(), &HeuristicBot);
            assert_eq!(a, b, "seed {seed}: search play must be deterministic");
        }
    }

    /// Not `#[ignore]`d, deliberately. This ran outside every gate for its whole life, and what
    /// hid there was not a marginal tuning regression: `evaluate` could not see the breeding
    /// area, so the search settled §6-4-1's breeding choice with a coin flip and hatched barely
    /// half the time. Deterministic despite the threads below: tests leave the search
    /// on its replay budget with no wall clock, so neither a slow host nor the scheduler can
    /// change the result.
    #[test]
    fn search_beats_heuristic_more_often_than_not() {
        // The 20 games are independent — each has its own seed and its own freshly built brains
        // (the drive budget is per-brain state), and only the winner survives — so they run
        // concurrently and the tally is order-independent. Run one after another this was ~33s,
        // which was most of the entire workspace test phase.
        let winners: Vec<Option<Pid>> = std::thread::scope(|scope| {
            let games: Vec<_> = (0..20u64)
                .map(|seed| scope.spawn(move || play_out(seed, &SearchBot::new(), &HeuristicBot).0))
                .collect();
            games
                .into_iter()
                // A panicking game must fail loudly: this crate's whole contract is that a brain
                // never panics, so swallowing it into a "draw" would hide exactly what we test for.
                .map(|g| g.join().expect("a self-play game panicked"))
                .collect()
        });
        let mut s_wins = 0i32;
        let mut h_wins = 0i32;
        for winner in winners {
            match winner {
                Some(0) => s_wins += 1,
                Some(1) => h_wins += 1,
                _ => {}
            }
        }
        // The bar is the HEURISTIC's own record from this seat, not a coin flip. Seat 0 leads
        // in this mirror, and HeuristicBot-vs-HeuristicBot over these same 20 seeds is 20:0 —
        // so "the search is not worse than the medium bot" means ~20 wins, and `s_wins >= h_wins`
        // would have accepted 10:10. It is deliberately not 20/20: two seeds of slack leave room
        // for a legitimate evaluation change to shift a game without failing the build.
        // (breeding invisible to `evaluate`) scored 8 here; the ceiling is 20.
        assert!(
            s_wins >= 18,
            "search must not throw away games the heuristic wins from this seat \
             (heuristic-vs-heuristic is 20:0): {s_wins} vs {h_wins}"
        );
    }

    #[test]
    fn act_input_only_exposes_a_masked_view() {
        // Structural fairness: the view a brain receives for its own seat hides the opponent's
        // hand (count only). (The brain literally cannot be handed the opponent's cards.)
        let reg = card_registry();
        let (engine, _res) = Engine::begin(deck(), deck(), 0, 1, &reg);
        let view = player_view(engine.game(), 0, &reg).expect("board query settles");
        assert!(matches!(view.players[0].hand, HandView::Owned(_)));
        assert!(matches!(view.players[1].hand, HandView::Hidden { .. }));
    }

    #[test]
    fn random_returns_none_on_empty_legal() {
        let reg = card_registry();
        let view = player_view(&engine_core::Game::new(), 0, &reg).expect("board query settles");
        let legal: Vec<Action> = Vec::new();
        let mut rng = SplitMix64::seeded(1);
        assert!(
            RandomBot
                .decide(
                    BotInput::Act {
                        view: &view,
                        legal: &legal
                    },
                    &reg,
                    &mut rng
                )
                .is_none()
        );
    }
}
