//! ST13-08 Chikurimon（チクリモン） — Black Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Mine], Virus.
//! Digivolve: cost 0 from a Lv.2 Black.
//! Effect: [All Turns] Players can't reduce play costs.
//! Inherited: (none)
//! Security: (none)
//!
//! A2: a board static — while Chikurimon is an active battle-area TOP card, BOTH players' play-cost
//! reductions are suppressed (`RuleLock::PlayCostReduction`, same mechanism as ST12-03 Solarmon).
//! §1-3-9: "play without paying its memory cost" is a free play (cost 0), NOT a reduction, so the
//! whole Legend-Arms "play it free" theme is unaffected — only `play_cost_mods` discounts are.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST13-08",
    name: "チクリモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::MINE],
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
    // suppression: with Chikurimon out it pays full, otherwise it pays base − 2.
    static REDUCER: CardDef = CardDef {
        number: "T-REDUCER",
        name: "Reducermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        play_cost_mods: &[PlayCostMod { reduction: |_| 2 }],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn play_reducer_memory_delta(with_chikurimon: bool) -> i32 {
        let reg = Registry::new(vec![&CARD, &REDUCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["T-REDUCER".into()];
        if with_chikurimon {
            g.players[1].battle.push(stack_of(99, &["ST13-08"])); // even the OPPONENT's counts
        }
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        10 - e.committed().memory
    }

    #[test]
    fn reduction_applies_without_chikurimon() {
        assert_eq!(play_reducer_memory_delta(false), 3); // 5 − 2
    }

    #[test]
    fn chikurimon_suppresses_the_reduction() {
        assert_eq!(play_reducer_memory_delta(true), 5); // full cost
    }
}
