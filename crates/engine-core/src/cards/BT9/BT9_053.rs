//! BT9-053 Zamielmon（ザミエールモン） — Green Digimon, Lv.5, DP 9000, play cost 8, Ultimate, [Wizard]/[Big
//! Death-Stars], Data.
//! Digivolve: Green Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A pure vanilla Ultimate — only its stats and single green Lv.4 cost-2 digivolve line. No
//! printed / inherited / security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-053",
    name: "ザミエールモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::BIG_DEATH_STARS],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-G4",
        name: "Greenfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A green Lv.4 base digivolves into Zamielmon for 2 — the single printed line.
    #[test]
    fn digivolves_from_green_lv4() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-G4"]));
        g.players[0].hand = vec!["BT9-053".into()];
        g.players[0].deck = vec!["T-G4".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "a green Lv.4 base digivolves into Zamielmon"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT9-053")),
            "Zamielmon is now the top of the green base's stack"
        );
    }
}
