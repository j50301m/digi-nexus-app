//! ST5-07 Jazardmon（ジャザードモン） — Black Digimon, Lv.4, DP 6000, play cost 5, Champion, [Machine Dragon], Data.
//! Digivolve: cost 2 from a Lv.3 Black.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Champion — stats + digivolve line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST5-07",
    name: "ジャザードモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Champion,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::MACHINE_DRAGON],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn digivolves_from_black_lv3_for_cost_two() {
        let reg = Registry::new(vec![&CARD, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-LV3"));
        g.players[0].hand.push("ST5-07".into());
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
        assert_eq!(c.memory, 3); // 5 − 2 digivolve cost
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-LV3", "ST5-07"]);
    }
}
