//! BT8-071 Psychemon（サイケモン） — Purple Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Reptile], Data.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [All Turns] Players can't reduce play costs.
//! Inherited: (none)
//! Security: (none)
//!
//! A board static — while Psychemon is an active battle-area TOP card, BOTH players' play-cost
//! reductions are suppressed (`RuleLock::PlayCostReduction`, the ST12-03 Solarmon idiom). The
//! engine skips the `play_cost_mods` reduction and the §7-2-2-1 DigiXros per-material reduction
//! inside the single cost functions. Boundaries from the official Q&A:
//!   * Q1754: it affects BOTH players (a `rules` lock is player-targeting, not card-targeting).
//!   * Q1755: a "play this card without paying the cost" (a FREE play) is NOT a reduction — still
//!     allowed (a free play pays nothing, never touches `play_cost_mods`).
//!   * Q1756: a reduction from a breeding-area Digimon is likewise blocked (the lock targets the
//!     PLAYER, so the source of the reduction is irrelevant).
//!   * Q1757: DigiXros is still possible, but its per-material reductions don't apply (so a card
//!     can't be declared when its post-Xros cost can't be paid).
//!     Digivolve/use costs are unaffected (the lock is `PlayCostReduction` only).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-071",
    name: "サイケモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::REPTILE],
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

    // A Digimon whose own play cost is reduced by 2 (condition always true) — to verify suppression.
    static REDUCER: CardDef = CardDef {
        number: "T-REDUCER",
        name: "Reducermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        play_cost_mods: &[PlayCostMod { reduction: |_| 2 }],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn play_reducer_memory_delta(with_psychemon: bool) -> i32 {
        let reg = Registry::new(vec![&CARD, &REDUCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // p0 side, headroom so the turn doesn't end
        g.players[0].hand = vec!["T-REDUCER".into()];
        if with_psychemon {
            g.players[1].battle.push(stack_of(99, &["BT8-071"])); // Q1754: even the OPPONENT's copy counts
        }
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        10 - e.committed().memory
    }

    #[test]
    fn reduction_applies_without_psychemon() {
        // play_cost 5 − 2 = 3.
        assert_eq!(play_reducer_memory_delta(false), 3);
    }

    #[test]
    fn psychemon_suppresses_the_reduction() {
        // Suppressed → full play cost 5 (Q1754: even from the opponent's Psychemon).
        assert_eq!(play_reducer_memory_delta(true), 5);
    }
}
