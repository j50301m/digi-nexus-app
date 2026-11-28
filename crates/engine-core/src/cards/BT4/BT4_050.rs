//! BT4-050 Liollmon（レオルモン） — Green Digimon, Lv.3, DP 5000, play cost 2, Rookie, [Holy Beast], Vaccine.
//! Digivolve: cost 2 from a Lv.2 Green.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie — only its stats and digivolve line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-050",
    name: "レオルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn digivolves_from_green_lv2_for_cost_two() {
        let reg = Registry::new(vec![&CARD, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].battle.push(on_field(1, "T-EGG"));
        g.players[0].hand = vec!["BT4-050".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 2); // 4 − 2
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-EGG", "BT4-050"]
        );
    }
}
