//! BT4-043 Crowmon（ヤタガラモン） — Yellow Digimon, Lv.5, DP 8000, play cost 5, Ultimate, [Mysterious Bird], Vaccine.
//! Digivolve: cost 3 from a Lv.4 Yellow.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Digimon — only its stats and digivolve line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-043",
    name: "ヤタガラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::MYSTERIOUS_BIRD],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn digivolves_from_yellow_lv4_for_cost_three() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-Y4"));
        g.players[0].hand = vec!["BT4-043".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 2); // 5 − 3
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-Y4", "BT4-043"]
        );
    }
}
