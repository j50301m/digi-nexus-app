//! EX7-015 Otamamon（オタマモン） — Blue Digimon, Lv.3, DP 3000, play cost 3, Rookie, Virus, [Amphibian]/[NSp].
//! Digivolve: Blue/Green Lv.2: Cost 0 (§4-24 dual-colour = TWO single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.2 w/[NSp] trait: Cost 0.
//! [Effect]
//!   [All Turns] Players can't reduce play costs.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3837 — "players can't reduce play costs" prevents costs from being reduced when play costs are
//!           to be paid; it affects BOTH players.
//!   Q3838 — a "play this card without paying the cost" (free play) is NOT a play-cost reduction, so
//!           it is still allowed.
//!   Q3840 — DigiXros itself is still possible, but its per-material reduction is voided; a card
//!           whose play cost then can't be paid can't be declared.
//!
//! - A2 board static: while Otamamon is a live battle-area TOP card, BOTH players' play-cost
//!   reductions are suppressed (`RuleLock::PlayCostReduction`, the ST12-03 / ST13-08 family). The
//!   engine skips the `play_cost_mods` reduction and the §7-2-2-1 DigiXros per-material reduction;
//!   free plays and digivolve/use costs are unaffected.
//! - digivolve[0]/[1] §4-24 dual-colour Blue/Green Lv.2 cost 0 = two single-colour OR lines; the
//!   [NSp]-text special line ([2]) rides the `traits` slot (no colour gate).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX7-015",
    name: "オタマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[NSp] trait: Cost 0 — the trait special line has no
        // colour gate (`digivolve_line_ok` accepts a Lv.2 source that carries [NSp]).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AMPHIBIAN, crate::TypeTrait::NSP],
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::PlayCostReduction,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Digimon whose own play cost is reduced by 2 — the suppression probe.
    static REDUCER: CardDef = CardDef {
        number: "T-REDUCER",
        name: "Reducermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        play_cost_mods: &[PlayCostMod { reduction: |_| 2 }],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn play_reducer_memory_delta(with_otamamon: bool) -> i32 {
        let reg = Registry::new(vec![&CARD, &REDUCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // p0 side, headroom so the turn doesn't end
        g.players[0].hand = vec!["T-REDUCER".into()];
        if with_otamamon {
            g.players[1].battle.push(stack_of(99, &["EX7-015"])); // even the OPPONENT's copy counts
        }
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        10 - e.committed().memory
    }

    #[test]
    fn reduction_applies_without_otamamon() {
        assert_eq!(play_reducer_memory_delta(false), 3, "play cost 5 − 2 = 3");
    }

    // REVERT-PROOF: with Otamamon in play the −2 reduction is suppressed → full cost 5.
    #[test]
    fn otamamon_suppresses_the_reduction() {
        assert_eq!(
            play_reducer_memory_delta(true),
            5,
            "reduction suppressed (both players)"
        );
    }
}
