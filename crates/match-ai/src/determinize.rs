//! Hidden-zone re-shuffling — the fairness foundation of the search bot.
//!
//! Search needs a full [`Game`] to simulate on, but a fair bot must not exploit hidden
//! information. Before any lookahead the cloned game is **determinized**: every zone the
//! searching seat cannot see is replaced by a uniformly random arrangement CONSISTENT with
//! that seat's masked view. From then on the searcher explores a plausible world, not the
//! true one — no amount of reading the simulated `Game` can leak real hidden state.
//!
//! Invariant (both directions tested below): `player_view(game, me)` is identical before
//! and after, AND the hidden arrangement genuinely changes across seeds — a no-op
//! "determinize" would pass the view check while silently making the search omniscient.
//!
//! Deliberately left at their TRUE values (known Level-1 approximations):
//! - the opponent's pool is their real hand ∪ deck ∪ face-down-security multiset, so the
//!   bot effectively "knows" the opponent's decklist (the standard determinization
//!   trade-off; multi-sample determinization is the Level-2 upgrade path);
//! - [`Player::hidden`] (A7 set-aside) and the face-down slots of a field pile
//!   (`StackCard::face_down`): pooling those with the main deck could
//!   deal an egg-deck-origin card into a hand — an impossible state the engine does not
//!   defend against. Both are rare; they stay untouched.

use engine_core::{Game, Pid};

use crate::answer::shuffle;
use crate::rng::SplitMix64;

/// Re-shuffle every zone `me` cannot see. An out-of-range `me` is a no-op (never panics).
pub(crate) fn determinize(game: &mut Game, me: Pid, rng: &mut SplitMix64) {
    game.shuffle_hidden_for_search(me, |cards| shuffle(cards, rng));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BotBrain, BotChoice, BotInput, RandomBot};
    use engine_core::{
        CardId, Deck, Engine, Game, Player, StepResult, card_registry, legal_actions, player_view,
    };

    /// Two-card alternating deck, so the pools contain DISTINCT cards (a mono-card pool
    /// would make "the arrangement changed" unobservable).
    fn mixed_deck() -> Deck {
        let mut main = Vec::new();
        for i in 0..50 {
            main.push(if i % 2 == 0 { "ST1-03" } else { "ST1-07" }.to_string());
        }
        Deck {
            main,
            eggs: vec!["ST1-01".to_string(); 5],
        }
    }

    /// Play `plies` random plies from `seed` and return the committed mid-game state.
    /// Both seats get the MIXED deck — a mono-card pool would make "the arrangement
    /// changed" unobservable (every permutation prints the same).
    fn mid_game(seed: u64, plies: u32) -> Game {
        let reg = card_registry();
        let (mut engine, mut res) = Engine::begin(mixed_deck(), mixed_deck(), 0, seed, &reg);
        for step in 0..plies {
            if engine.committed().result.is_some() {
                break;
            }
            let mut rng = SplitMix64::seeded(seed ^ u64::from(step).rotate_left(17));
            let choice = match res {
                StepResult::AwaitDecision => {
                    let d = match engine.decision() {
                        Some(d) => d.clone(),
                        None => break,
                    };
                    let view =
                        player_view(engine.game(), d.chooser, &reg).expect("board query settles");
                    RandomBot.decide(
                        BotInput::Answer {
                            view: &view,
                            decision: &d,
                        },
                        &reg,
                        &mut rng,
                    )
                }
                StepResult::Idle => {
                    let g = engine.committed();
                    let view = player_view(g, g.turn, &reg).expect("board query settles");
                    let legal = legal_actions(g, &reg).expect("board query settles");
                    RandomBot.decide(
                        BotInput::Act {
                            view: &view,
                            legal: &legal,
                        },
                        &reg,
                        &mut rng,
                    )
                }
                // A board the engine cannot resolve: stop this play-out rather than loop on an
                // action that will never commit.
                StepResult::Failed(_) => break,
            };
            res = match choice {
                Some(BotChoice::Answer(a)) => engine.resume(a),
                Some(BotChoice::Act(a)) => engine.act(a),
                None => break,
            };
        }
        engine.committed().clone()
    }

    /// Every card a player owns across the zones `redeal` touches (order-insensitive).
    fn touched_multiset(p: &Player) -> Vec<CardId> {
        let mut all: Vec<CardId> = Vec::new();
        all.extend(p.hand.iter().map(|c| c.number().clone()));
        all.extend(p.deck.iter().map(|c| c.number().clone()));
        all.extend(p.egg_deck.iter().map(|c| c.number().clone()));
        all.extend(p.security.iter().map(|s| s.card.number().clone()));
        all.sort();
        all
    }

    #[test]
    fn determinize_preserves_masked_view() {
        // The fairness invariant: what `me` can see must be BYTE-IDENTICAL before/after,
        // and no card may be created or lost (per-player multiset over the touched zones).
        let reg = card_registry();
        let mut saw_faceup = false;
        for seed in 0..6u64 {
            let mut g = mid_game(seed, 40);
            // Flip one security card face-up on each side: random ST1 play never produces
            // one, which would leave the "face-up stays put" assertion below vacuous.
            for p in 0..2 {
                crate::edit_players(&mut g, |players| {
                    if let Some(s) = players[p].security.first_mut() {
                        s.faceup = true;
                        saw_faceup = true;
                    }
                });
            }
            for me in 0..2usize {
                let mut d = g.clone();
                let mut rng = SplitMix64::seeded(seed ^ 0xD1CE);
                determinize(&mut d, me, &mut rng);
                let before =
                    serde_json::to_string(&player_view(&g, me, &reg).expect("board query settles"))
                        .expect("view");
                let after =
                    serde_json::to_string(&player_view(&d, me, &reg).expect("board query settles"))
                        .expect("view");
                assert_eq!(before, after, "seed {seed} me {me}: masked view changed");
                for p in 0..2usize {
                    assert_eq!(
                        touched_multiset(&g.players[p]),
                        touched_multiset(&d.players[p]),
                        "seed {seed} me {me}: player {p} card multiset changed"
                    );
                    assert_eq!(g.players[p].hand.len(), d.players[p].hand.len());
                    assert_eq!(g.players[p].deck.len(), d.players[p].deck.len());
                    let faceup = |g: &Game| {
                        g.players[p]
                            .security
                            .iter()
                            .enumerate()
                            .filter(|(_, s)| s.faceup)
                            .map(|(i, s)| (i, s.card.clone()))
                            .collect::<Vec<_>>()
                    };
                    assert_eq!(faceup(&g), faceup(&d), "face-up security must stay put");
                }
            }
        }
        assert!(
            saw_faceup,
            "fixture must contain a face-up security card, or the stay-put check is vacuous"
        );
    }

    #[test]
    fn determinize_actually_randomizes() {
        // The other half of fairness: a no-op determinize passes the view check while
        // making the search omniscient. The opponent's hand contents and the bot's own
        // deck order must genuinely change for at least one seed.
        let g = mid_game(3, 40);
        let me = 0usize;
        assert!(
            !g.players[1].hand.is_empty() && g.players[0].deck.len() > 1,
            "precondition: the mid-game state must have an opp hand and own deck to shuffle"
        );
        let mut opp_hand_changed = false;
        let mut own_deck_changed = false;
        for seed in 0..10u64 {
            let mut d = g.clone();
            let mut rng = SplitMix64::seeded(seed);
            determinize(&mut d, me, &mut rng);
            opp_hand_changed |= d.players[1].hand != g.players[1].hand;
            own_deck_changed |= d.players[0].deck != g.players[0].deck;
        }
        assert!(
            opp_hand_changed,
            "opponent hand never re-dealt across 10 seeds"
        );
        assert!(
            own_deck_changed,
            "own deck order never changed across 10 seeds"
        );
    }
}
