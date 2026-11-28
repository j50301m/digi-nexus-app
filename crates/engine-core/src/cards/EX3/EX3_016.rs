//! EX3-016 SnowAgumon（ユキアグモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Dinosaur], Vaccine, rarity U.
//! Digivolve: Blue Lv.2, cost 0.
//! Effect: (none)
//! Inherited: [Opponent's Turn] When an opponent's Digimon with no digivolution cards would
//!            digivolve, increase the digivolution cost by 1.
//! Security: (none)
//!
//! - M3: the inherited surcharge is the declarative `opponent_digivolve_surcharge: 1`
//!   field — counted by `Reader::digivolve_line_costs` / `dna_cost` ONLY while this card is a
//!   digivolution card (an under-card of an opponent Digimon). Q3379: two copies under one Digimon
//!   stack +2; Q3380/Q3381: a DNA digivolve is ONE digivolution, so +1 once.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX3-016",
    name: "ユキアグモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    opponent_digivolve_surcharge: 1,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue Lv.2 egg source and a blue Lv.3 hand card to digivolve into (no under-cards).
    static EGG2: CardDef = CardDef {
        number: "T-EGG2",
        name: "Eggmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    static ROOKIE3: CardDef = CardDef {
        number: "T-RK3",
        name: "Rookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Drive a real player digivolve (memory-delta observes the paid cost, since `digivolve_costs`
    // is not a public Engine method). p0 digivolves a NO-under-cards Lv.2 → Lv.3 (printed cost 2);
    // p1 has a SnowAgumon as a digivolution card → the cost is surcharged to 3 (5 → 2 memory).
    fn setup(p1_under: &[&str], p0_source: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0; // p0 (SnowAgumon owner p1's OPPONENT) is the turn player = digivolver
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, p0_source)];
        g.players[0].hand = vec!["T-RK3".into()];
        g.players[0].deck = vec!["T-EGG2".into(); 2]; // §8-1-3 draw
        g.players[1].battle = vec![inst(2, p1_under)];
        g
    }

    #[test]
    fn surcharges_opponent_no_undercard_digivolve() {
        let reg = Registry::new(vec![&CARD, &EGG2, &ROOKIE3]);
        // p1's Digimon carries SnowAgumon as an UNDER-card (T-RK3 on top) → inherited surcharge live.
        let g = setup(&["EX3-016", "T-RK3"], &["T-EGG2"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 2, "printed cost 2 + surcharge 1 = 3");
    }

    // Two SnowAgumon under-cards stack the surcharge (+2), Q3379 → cost 4 (5 → 1).
    #[test]
    fn two_copies_stack_the_surcharge() {
        let reg = Registry::new(vec![&CARD, &EGG2, &ROOKIE3]);
        // Two SnowAgumon under-cards (T-RK3 on top) → +2 surcharge.
        let g = setup(&["EX3-016", "EX3-016", "T-RK3"], &["T-EGG2"]);
        let mut e = Engine::new(g, &reg);
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(e.committed().memory, 1, "2 + 2 = 4 → 5-4 = 1");
    }

    // A digivolving source WITH digivolution cards is not surcharged (cost 2, 5 → 3).
    #[test]
    fn no_surcharge_when_source_has_undercards() {
        let reg = Registry::new(vec![&CARD, &EGG2, &ROOKIE3]);
        // A live surcharge source is present (SnowAgumon under-card), but the digivolving SOURCE has
        // its own under-card → "no digivolution cards" is false → surcharge does not apply.
        let g = setup(&["EX3-016", "T-RK3"], &["T-EGG2", "T-EGG2"]);
        let mut e = Engine::new(g, &reg);
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            e.committed().memory,
            3,
            "source has digivolution cards → no surcharge (cost 2)"
        );
    }
}
