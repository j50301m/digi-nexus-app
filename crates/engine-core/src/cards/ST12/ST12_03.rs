//! ST12-03 Solarmon（ソーラーモン） — Red Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Machine], Vaccine.
//! Digivolve: 0 from a Lv.2 Red.
//! Effect: [All Turns] Players can't reduce play costs.
//! Inherited: (none)
//! Security: (none)
//!
//! A2: a board static — while Solarmon is an active battle-area TOP card, BOTH players' play-cost
//! reductions are suppressed (`RuleLock::PlayCostReduction` in the `rules` family). The engine
//! skips the `play_cost_mods` reduction and the §7-2-2-1 DigiXros per-material reduction inside
//! the single cost functions; "play without paying" (a free play) and digivolve/use costs are
//! unaffected.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST12-03",
    name: "ソーラーモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::MACHINE],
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

    // A Digimon whose own play cost is reduced by 2 (condition always true) — to verify the
    // suppression: with Solarmon out it pays full, otherwise it pays base − 2.
    static REDUCER: CardDef = CardDef {
        number: "T-REDUCER",
        name: "Reducermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        play_cost_mods: &[PlayCostMod { reduction: |_| 2 }],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn play_reducer_memory_delta(with_solarmon: bool) -> i32 {
        let reg = Registry::new(vec![&CARD, &REDUCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // p0 side, headroom so the turn doesn't end
        g.players[0].hand = vec!["T-REDUCER".into()];
        if with_solarmon {
            g.players[1].battle.push(stack_of(99, &["ST12-03"])); // even the OPPONENT's Solarmon counts
        }
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // p0 paid C → memory moved from 10 to (10 − C); return C.
        10 - e.committed().memory
    }

    #[test]
    fn reduction_applies_without_solarmon() {
        // play_cost 5 − 2 = 3.
        assert_eq!(play_reducer_memory_delta(false), 3);
    }

    #[test]
    fn solarmon_suppresses_the_reduction() {
        // Suppressed → full play cost 5 (even from the opponent's Solarmon).
        assert_eq!(play_reducer_memory_delta(true), 5);
    }
}
