//! BT8-052 Drimogemon（ドリモゲモン） — Green Digimon, Lv.4, DP 5000, play cost 5, Champion, [Beast], Data.
//! Digivolve: Green Lv.3: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A pure vanilla Champion — only its stats and single digivolve line. No printed/inherited/security
//! boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-052",
    name: "ドリモゲモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 1,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEAST],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE3: CardDef = CardDef {
        number: "T-BASE3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Vanilla: digivolves from a green Lv.3 for 1, ending as Drimogemon.
    #[test]
    fn digivolves_from_green_lv3_for_one() {
        let reg = Registry::new(vec![&CARD, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BASE3"]));
        g.players[0].hand = vec!["BT8-052".into()];
        g.players[0].deck = vec!["T-BASE3".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT8-052")
        );
        assert_eq!(c.memory, 4, "green Lv.3 line cost 1");
    }
}
