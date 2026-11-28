//! ST5-02 Jazamon（ジャザモン） — Black Digimon, Lv.3, DP 4000, play cost 2, Rookie, [Bird Dragon], Data.
//! Digivolve: cost 1 from a Lv.2 Black.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie — stats + digivolve line only, no printed/inherited/security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST5-02",
    name: "ジャザモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Rookie,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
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
    traits: &[crate::TypeTrait::BIRD_DRAGON],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn digivolves_from_black_lv2_for_cost_one() {
        let reg = Registry::new(vec![&CARD, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-EGG"));
        g.players[0].hand.push("ST5-02".into());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 4); // 5 − 1 digivolve cost
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-EGG", "ST5-02"]);
    }
}
