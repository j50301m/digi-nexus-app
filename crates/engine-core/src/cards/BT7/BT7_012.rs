//! BT7-012 Brachiomon（ブラキモン） — Red Digimon, Lv.5, DP 10000, play cost 7, Ultimate, [Plesiosaur], Data.
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A pure vanilla Ultimate — only its stats and digivolve line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT7-012",
    name: "ブラキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::PLESIOSAUR],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn digivolves_from_red_lv4_for_cost_three() {
        let reg = Registry::new(vec![&CARD, &L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-L4"));
        g.players[0].hand = vec!["BT7-012".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 2, "5 − 3");
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 10000);
    }
}
