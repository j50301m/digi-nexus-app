//! EX2-033 Locomon（ロコモン） — Digimon / Black / Lv.5 / DP 7000 / play 6 / Ultimate / Data / [Machine].
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect] [Your Turn] When this Digimon would digivolve into a [GroundLocomon] in your hand,
//!            reduce the digivolution cost by 1.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - a self digivolve-cost cut = a `DigivolveCostMod` (the EX1-052 Etemon / ST10-04 Gatomon idiom),
//!   NOT a `When` effect: while THIS Locomon sits as a battle-area top on YOUR turn, any digivolution
//!   INTO a hand card named [GroundLocomon] costs 1 less memory (`delta: 1`, `applies = name_contains
//!   "グランドロコモン"`). A breeding Locomon never discounts — the zone gate, not
//!   `ActiveAt::Top` (which labels a breeding stack's top as well). Reads only the target's static
//!   name → no recursion.

use crate::card_query::catalog::ex2_033 as query;
use crate::cards::prelude::*;

/// The digivolution TARGET (an in-hand card) is named [GroundLocomon].
fn into_ground_locomon(def: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&def)
}

pub static CARD: CardDef = CardDef {
    number: "EX2-033",
    name: "ロコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: Some(DigivolveOrigin::Hand),
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_ground_locomon,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 hand card named "グランドロコモン" to digivolve Locomon into (printed cost 11 → 10).
    static GROUND: CardDef = CardDef {
        number: "T-GRND",
        name: "グランドロコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // An unrelated Lv.6 → no discount.
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Digivolving Locomon → GroundLocomon costs 3 - 1 = 2 memory (start 5 → 3). An unrelated
    // target costs the full 3 (start 5 → 2).
    #[test]
    fn discounts_only_ground_locomon() {
        let reg = Registry::new(vec![&CARD, &GROUND, &OTHER]);

        let run_dv = |target: &str| -> i32 {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 5;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &["EX2-033"]));
            g.players[0].hand = vec![target.into()];
            g.players[0].deck = vec!["T-OTH".into()]; // draw-1 on digivolve
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = e.answer_choice(Answer::Iids(vec![]));
            }
            e.committed().memory
        };

        assert_eq!(
            run_dv("T-GRND"),
            3,
            "GroundLocomon: cost 3 reduced by 1 = 2 (5 → 3)"
        );
        assert_eq!(
            run_dv("T-OTH"),
            2,
            "unrelated target: full cost 3, no discount (5 → 2)"
        );
    }
}
