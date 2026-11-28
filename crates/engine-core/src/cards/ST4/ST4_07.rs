//! ST4-07 Kuwagamon（クワガーモン） — Green Digimon, Lv.4, DP 6000, play cost 5, Champion, [Insectoid], Virus.
//! Digivolve: cost 2 from a Lv.3 Green.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST4-07",
    name: "クワガーモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Champion,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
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
    traits: &[crate::TypeTrait::INSECTOID],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn digivolves_from_green_lv3_for_cost_two() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(on_field(1, "T-SRC"));
        g.players[0].hand = vec!["ST4-07".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 8); // started 10, cost-2 paid toward the opponent
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-SRC", "ST4-07"]
        );
    }
}
