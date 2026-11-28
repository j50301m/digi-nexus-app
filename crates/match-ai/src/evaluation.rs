//! [`evaluate`] — a generic board scorer from one seat's perspective.
//!
//! It reads only **generic board metrics** (security, board presence, breeding, DP, hand,
//! memory) — no card-specific knowledge — so it serves any deck. `SearchBot` scores every node
//! it explores with this, via `BotSim`; it is the ONLY consumer. (`HeuristicBot` does not call
//! it — medium ranks actions with its own `score_action`/`action_penalty` prior.)

use engine_core::{Pid, PlayerSideView, PlayerView};

const WIN: i32 = 1_000_000;
const SECURITY_W: i32 = 1500;
const BOARD_COUNT_W: i32 = 600;
/// A Digimon in the breeding area: §3-4-7-3…8 keeps it out of reach of effects (it can't be
/// chosen or affected), and §6-4-1's move turns it into a battle body for no memory.
///
/// Priced BELOW `BOARD_COUNT_W` because §4-3-6…8 give the battle area what breeding lacks —
/// only a battle-area Digimon can attack, block, or make a security check. (That ordering also
/// has to hold or the bot would hoard in breeding; the `const _` below makes it a compile error
/// rather than a promise.)
///
/// Scoring the zone AT ALL is the point: while it was invisible, §6-4-1's "hatch"
/// and "do nothing" evaluated identically, and `enumerate_answers` puts `construct_answer`'s
/// `rng.below(labels.len())` first for a `ChooseMode` — so the tie handed the whole breeding
/// phase to a coin flip. Measured over 20 games: 22 hatches taken of 40 available, 3 games with
/// none at all; with this term, 40 of 40.
///
/// PRESENCE only, no DP: `player_view` reports `effective_dp: None` for breeding instances by
/// design (§3-4-7 dormancy — note it has explicit exceptions, e.g. `{Breeding}` §15-14-4 and
/// `<Training>` §16-41). Sizing the body would mean passing the registry into `evaluate` to read
/// printed DP — a signature change for a term that measured no difference (see
/// notes, which also record why `determinize` makes that non-trivial).
const BREEDING_W: i32 = 400;
/// Enforced at compile time, not in a test: a breeding weight at or above the battle weight
/// makes parking in breeding score better than moving out, and the bot would hoard there.
const _: () = assert!(BREEDING_W < BOARD_COUNT_W);
const HAND_W: i32 = 350;
/// Memory inside 3 of centre, either direction — §6-5 makes "opponent-side 3" the price of
/// merely passing, so those points are the cost of doing business, not a loss.
const MEMORY_W: i32 = 80;
/// Each point pushed BEYOND opponent-side 3, priced near one security card: this is what makes
/// a 12-cost hard-play out of memory 3 stop paying for itself in DP.
const MEMORY_OVERPASS_W: i32 = 1500;
/// Board DP is worth 300 per 1000 — a 13000-DP body ≈ 2.6 security cards. At the old 1:1 it
/// scored like 8.6, which swamped every other term and made "play the biggest body in hand"
/// look free no matter what the memory swing was.
const DP_NUM: i32 = 3;
const DP_DEN: i32 = 10;

/// Score a committed board from `me`'s seat: higher = better for `me`.
pub fn evaluate(view: &PlayerView, me: Pid) -> i32 {
    if let Some(result) = view.result {
        return match result {
            engine_core::GameResult::Draw => 0,
            engine_core::GameResult::Win { player } => {
                if player == me {
                    WIN
                } else {
                    -WIN
                }
            }
        };
    }
    let me = me.min(1);
    let opp = 1 - me;
    let (mine, theirs) = match (view.players.get(me), view.players.get(opp)) {
        (Some(a), Some(b)) => (a, b),
        _ => return 0,
    };
    let mut s: i32 = 0;
    s = s.saturating_add(
        diff(security_total(mine), security_total(theirs)).saturating_mul(SECURITY_W),
    );
    s = s
        .saturating_add(diff(mine.battle.len(), theirs.battle.len()).saturating_mul(BOARD_COUNT_W));
    s = s.saturating_add(
        diff(mine.breeding.len(), theirs.breeding.len()).saturating_mul(BREEDING_W),
    );
    s = s.saturating_add(diff(mine.hand_count(), theirs.hand_count()).saturating_mul(HAND_W));
    s = s.saturating_add(dp_term(board_dp(mine).saturating_sub(board_dp(theirs))));
    // `view.memory` is from p0's perspective (+ = toward p0); having memory toward `me` is good.
    let mem_me = if me == 0 {
        view.memory
    } else {
        view.memory.saturating_neg()
    };
    s.saturating_add(memory_term(mem_me))
}

/// DP totals are in the thousands, so they are scaled rather than added raw.
fn dp_term(dp_diff: i32) -> i32 {
    dp_diff.saturating_mul(DP_NUM) / DP_DEN
}

/// The memory term from `me`'s perspective (`mem_me` > 0 = toward me), piecewise per §6-5.
///
/// Only the OPPONENT-side overshoot is priced steeply. A symmetric curve would inflate every
/// mid-action frontier node: the search floors a node's value at its own evaluation, so "I
/// hold 9 memory" would read as a permanent bonus no handover leaf could match, and the bot
/// would sit on memory rather than spend it. Own memory's value is realised by the actions
/// the search expands with it, so scoring it statically as well is double-counting.
fn memory_term(mem_me: i32) -> i32 {
    let band = mem_me.clamp(-3, 3).saturating_mul(MEMORY_W);
    let overpass = mem_me
        .saturating_neg()
        .saturating_sub(3)
        .max(0)
        .saturating_mul(MEMORY_OVERPASS_W);
    band.saturating_sub(overpass)
}

fn diff(a: usize, b: usize) -> i32 {
    (a as i32).saturating_sub(b as i32)
}

fn security_total(side: &PlayerSideView) -> usize {
    // Face-up cards are already counted in `security_count`.
    side.security_count
}

fn board_dp(side: &PlayerSideView) -> i32 {
    side.battle
        .iter()
        .filter_map(|i| i.effective_dp)
        .fold(0i32, |acc, d| acc.saturating_add(d))
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_core::{
        CardDef, CardNumber, CardType, Color, Game, Iid, Instance, Registry, SecCard,
        card_registry, player_view,
    };

    /// What a §6-4-1 hatch actually puts in the breeding area. §4-3-1 treats a Digi-Egg on the
    /// field as a Digimon, and `evaluate` only counts the zone — but the fixture should be the
    /// real thing, so a future "only count Digimon" change is caught here instead of in a game.
    static EGG: CardDef = CardDef {
        number: "E-EGG",
        name: "Egg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static MEGA: CardDef = CardDef {
        number: "E-MEGA",
        name: "Mega",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static ROOKIE: CardDef = CardDef {
        number: "E-ROOKIE",
        name: "Rookie",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn test_registry() -> Registry {
        Registry::new(vec![&MEGA, &ROOKIE, &EGG])
    }

    #[test]
    fn reserved_hand_cards_keep_their_value_from_either_seat() {
        let registry = test_registry();
        let game = Game::new();
        let mut players = game.players.clone();
        players[0].hand = vec![ROOKIE.number.into()];
        let game = game.with_players(players);
        let mut view = player_view(&game, 0, &registry).unwrap();
        let before = [evaluate(&view, 0), evaluate(&view, 1)];
        view.players[0].hand_count = Some(2);
        assert_eq!(evaluate(&view, 0), before[0] + HAND_W);
        assert_eq!(evaluate(&view, 1), before[1] - HAND_W);
    }

    fn inst(iid: Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.into()])
    }

    /// Seat 0's board: `mine` on the field, `memory` from seat 0's perspective.
    fn score_board(reg: &Registry, mine: &[&str], memory: i32) -> i32 {
        let mut g = Game::new();
        for (n, card) in mine.iter().enumerate() {
            crate::edit_players(&mut g, |players| {
                players[0].battle.push(inst(n as Iid + 1, card));
            });
        }
        g.memory = memory;
        evaluate(&player_view(&g, 0, reg).expect("board query settles"), 0)
    }

    /// Seat 0's two Digimon zones, memory at centre. Scored from seat 0.
    fn score_zones(reg: &Registry, battle: &[&str], breeding: &[&str]) -> i32 {
        score_zones_seat(reg, battle, breeding, 0)
    }

    /// As `score_zones`, but scored from `me` — so a test can check the term from the side that
    /// does NOT own the cards. Every other differential term here is asserted from both seats;
    /// two independent reviewers showed that hard-coding `players[0]`/`players[1]` in the new
    /// breeding term passed the whole suite while only seat 0 was ever the viewer.
    fn score_zones_seat(reg: &Registry, battle: &[&str], breeding: &[&str], me: Pid) -> i32 {
        let mut g = Game::new();
        for (n, card) in battle.iter().enumerate() {
            crate::edit_players(&mut g, |players| {
                players[0].battle.push(inst(n as Iid + 1, card));
            });
        }
        for (n, card) in breeding.iter().enumerate() {
            crate::edit_players(&mut g, |players| {
                players[0].breeding.push(inst(n as Iid + 100, card));
            });
        }
        evaluate(&player_view(&g, me, reg).expect("board query settles"), me)
    }

    #[test]
    fn hatching_beats_doing_nothing() {
        // The breeding area was absent from `evaluate`, so §6-4-1's "hatch" and "do
        // nothing" scored IDENTICALLY — and the search's first candidate for a `ChooseMode` is
        // `construct_answer`'s `rng.below(labels.len())`, so the tie was settled by a coin flip
        // (measured 22 hatches where 40 were available). A tie here IS the bug: assert a strict
        // gain, not merely "not worse".
        let reg = test_registry();
        assert!(
            score_zones(&reg, &[], &["E-EGG"]) > score_zones(&reg, &[], &[]),
            "a hatched Digi-Egg must be worth strictly more than an empty breeding area"
        );
        // The term is a difference, so the opponent's breeding must count against me. Without
        // this, `diff(mine.breeding.len(), 0)` — the opponent's side simply dropped — passes
        // every other test in the crate.
        assert!(
            score_zones_seat(&reg, &[], &["E-EGG"], 1) < 0,
            "the opponent's hatched Digi-Egg must score against me"
        );
    }

    #[test]
    fn moving_out_of_breeding_is_always_a_strict_gain() {
        // A smoke check, NOT regression coverage — it also passes at `BREEDING_W = 0`, and the
        // `const _` on the weights makes it true for every value that compiles. The invariant
        // it names (breeding priced below the battle area, or the bot hoards there) is enforced
        // by that `const _`; this only confirms `evaluate` really does order the two zones that
        // way once §6-4-1's move has happened.
        let reg = test_registry();
        for card in ["E-ROOKIE", "E-MEGA"] {
            let moved = score_zones(&reg, &[card], &[]);
            let parked = score_zones(&reg, &[], &[card]);
            assert!(
                moved > parked,
                "{card}: moving out ({moved}) must beat parking in breeding ({parked})"
            );
        }
    }

    #[test]
    fn dumping_memory_for_a_big_body_scores_worse_than_a_cheap_board() {
        // The bug: from memory 3, hard-playing a 12-cost 13000-DP body hands the
        // opponent 9 memory, while a 3-cost 4000-DP body hands over exactly what passing
        // would (§6-5). The cheap board must score higher, or the bot keeps hard-playing.
        let reg = test_registry();
        let hard_play = score_board(&reg, &["E-MEGA"], -9);
        let cheap_play = score_board(&reg, &["E-ROOKIE"], -3);
        assert!(
            cheap_play > hard_play,
            "cheap board ({cheap_play}) must beat the hard-played mega ({hard_play})"
        );
    }

    #[test]
    fn memory_beyond_the_pass_baseline_costs_far_more_per_point() {
        // §6-5: passing already hands the opponent 3, so the first 3 points are the price of
        // doing business; each point beyond is a real tempo loss (~1 security card).
        let reg = test_registry();
        let inside_band = score_board(&reg, &[], -1) - score_board(&reg, &[], -3);
        let one_past = score_board(&reg, &[], -3) - score_board(&reg, &[], -4);
        assert!(
            one_past > inside_band.saturating_mul(4),
            "a point past the baseline ({one_past}) must dwarf a point inside it ({inside_band})"
        );
        assert!(
            one_past >= SECURITY_W,
            "a point past the baseline ({one_past}) is priced near one security card"
        );
    }

    #[test]
    fn own_side_memory_is_not_scored_as_a_hoardable_asset() {
        // Only the opponent-side overshoot is priced steeply. A symmetric curve would make a
        // large own-side reserve read as a permanent bonus that no handover leaf can match —
        // and because the search floors a node at its own evaluation, the bot would sit on
        // memory instead of spending it. Own memory's value comes from the actions the search
        // expands with it.
        let reg = test_registry();
        assert_eq!(
            score_board(&reg, &["E-ROOKIE"], 9),
            score_board(&reg, &["E-ROOKIE"], 3),
            "memory past 3 on my own side must add nothing static"
        );
    }

    #[test]
    fn a_dp_advantage_is_worth_less_than_the_security_it_would_cost() {
        // DP at 300 per 1000: outsizing the opponent's body by 9000 DP (13000 vs 4000, same
        // board count) is worth less than the 2 security cards it takes to get there. At the
        // old 1:1 weight that same gap scored +9000 — 6 security — which is why any DP gain
        // swamped every other term.
        let reg = test_registry();
        let mut g = Game::new();
        crate::edit_players(&mut g, |players| {
            players[0].battle.push(inst(1, "E-MEGA"));
        });
        crate::edit_players(&mut g, |players| {
            players[1].battle.push(inst(2, "E-ROOKIE"));
        });
        crate::edit_players(&mut g, |players| {
            players[1].security = vec![SecCard::down("E-ROOKIE".into()); 2];
        });
        let v = player_view(&g, 0, &reg).expect("board query settles");
        assert!(
            evaluate(&v, 0) < 0,
            "a 9000-DP body advantage must not outweigh 2 security cards"
        );
    }

    #[test]
    fn a_draw_is_neutral_for_both_seats_even_with_unequal_security() {
        let reg = card_registry();
        let mut g = Game::new();
        crate::edit_players(&mut g, |players| {
            players[0].security = vec![SecCard::down("ST1-02".into()); 5];
        });
        g.result = Some(engine_core::GameResult::Draw);
        let v = player_view(&g, 0, &reg).expect("board query settles");
        assert_eq!(evaluate(&v, 0), 0);
        assert_eq!(evaluate(&v, 1), 0);
    }

    #[test]
    fn winner_dominates() {
        let reg = card_registry();
        let mut g = Game::new();
        g.result = Some(engine_core::GameResult::Win { player: 0 });
        let v = player_view(&g, 0, &reg).expect("board query settles");
        assert!(evaluate(&v, 0) > 100_000);
        assert!(evaluate(&v, 1) < -100_000);
    }

    #[test]
    fn more_security_scores_higher() {
        let reg = card_registry();
        let mut g = Game::new();
        crate::edit_players(&mut g, |players| {
            players[0].security = vec![SecCard::down("ST1-02".into()); 5];
        });
        crate::edit_players(&mut g, |players| {
            players[1].security = vec![SecCard::down("ST1-02".into()); 2];
        });
        let v = player_view(&g, 0, &reg).expect("board query settles");
        assert!(
            evaluate(&v, 0) > 0,
            "more security than the opponent is good"
        );
        assert!(evaluate(&v, 1) < 0, "fewer security is bad");
    }
}
