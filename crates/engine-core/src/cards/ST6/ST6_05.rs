//! ST6-05 Elecmon（エレキモン） — Purple Digimon, Lv.3, DP 5000, play cost 4, Rookie, [Mammal], Virus.
//! Digivolve: cost 0 from a Lv.2 Purple.
//! Effect: (none)  /  Inherited: (none)  /  Security: (none)
//!
//! A vanilla Rookie — stats + digivolve line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST6-05",
    name: "エレキモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Rookie,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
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
    traits: &[crate::TypeTrait::MAMMAL],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn digivolves_from_purple_lv2_for_cost_zero() {
        let reg = Registry::new(vec![&CARD, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 2;
        g.players[0].battle.push(on_field(1, "T-EGG"));
        g.players[0].hand.push("ST6-05".into());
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
        assert_eq!(c.memory, 2); // cost 0
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-EGG", "ST6-05"]);
    }
}
