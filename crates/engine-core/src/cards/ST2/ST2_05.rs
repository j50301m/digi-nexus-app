//! ST2-05 Ikkakumon（イッカクモン） — Blue Digimon, Lv.4, DP 5000, play cost 4, [Sea Beast].
//! Digivolve: cost 2 from Lv.3 Blue.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST2-05",
    name: "イッカクモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::SEA_BEAST],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    static BLUE_LV3: CardDef = CardDef {
        number: "T-BLV3",
        name: "Bluelv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn digivolves_from_blue_lv3_for_cost_two() {
        // §8-1: digivolve ST2-05 (Lv.4, cost 2, Blue) from a Blue Lv.3 base. The cost-2
        // line is paid (memory shifts toward the opponent ⇒ -2 from p0's view) and the
        // card stacks on top.
        let reg = Registry::new(vec![&CARD, &BLUE_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-BLV3"));
        g.players[0].hand.push("ST2-05".into());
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
        assert_eq!(c.memory, -2); // §8-1-3: cost 2 paid toward the opponent
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-BLV3", "ST2-05"]); // stacked on top
        assert_eq!(c.players[0].hand.len(), 0); // moved out of hand
    }
}
