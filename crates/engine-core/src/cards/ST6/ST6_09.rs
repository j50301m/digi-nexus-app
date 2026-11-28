//! ST6-09 Kyukimon（キュウキモン） — Purple Digimon, Lv.5, DP 9000, play cost 6, Ultimate, [Mysterious Beast], Virus.
//! Digivolve: cost 3 from a Lv.4 Purple.
//! Effect: (none)  /  Inherited: (none)  /  Security: (none)
//!
//! A vanilla Ultimate — stats + digivolve line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST6-09",
    name: "キュウキモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::MYSTERIOUS_BEAST],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn digivolves_from_purple_lv4_for_cost_three() {
        let reg = Registry::new(vec![&CARD, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].battle.push(on_field(1, "T-LV4"));
        g.players[0].hand.push("ST6-09".into());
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
        assert_eq!(c.memory, 3); // 6 − 3
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-LV4", "ST6-09"]);
    }
}
