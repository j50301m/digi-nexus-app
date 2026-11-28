//! BT9-045 Elecmon（エレキモン） — Green Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Mammal], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A pure vanilla Rookie — only its stats and single green Lv.2 cost-0 digivolve line. No
//! printed / inherited / security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-045",
    name: "エレキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MAMMAL],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        play_cost: CardNumber::ABSENT,
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A green Lv.2 base digivolves into Elecmon for 0 — the single printed line.
    #[test]
    fn digivolves_from_green_lv2() {
        let reg = Registry::new(vec![&CARD, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-EGG"]));
        g.players[0].hand = vec!["BT9-045".into()];
        g.players[0].deck = vec!["T-EGG".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "a green Lv.2 base digivolves into Elecmon"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT9-045")),
            "Elecmon is now the top of the green base's stack"
        );
    }
}
