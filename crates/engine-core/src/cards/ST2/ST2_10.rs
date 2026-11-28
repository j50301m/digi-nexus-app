//! ST2-10 Plesiomon（プレシオモン） — Blue Digimon, Lv.6, DP 12000, play cost 10, [Plesiosaur].
//! Digivolve: cost 2 from Lv.5 Blue.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST2-10",
    name: "プレシオモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Mega,
    colors: &[Color::Blue],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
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
    traits: &[crate::TypeTrait::PLESIOSAUR],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    static BLUE_LV5: CardDef = CardDef {
        number: "T-BLV5",
        name: "Bluelv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    #[test]
    fn digivolves_from_blue_lv5_for_cost_two() {
        // §8-1: digivolve ST2-10 (Lv.6, cost 2, Blue) from a Blue Lv.5 base. The cost-2
        // line is paid (memory shifts toward the opponent ⇒ -2 from p0's view) and the
        // card stacks on top.
        let reg = Registry::new(vec![&CARD, &BLUE_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-BLV5"));
        g.players[0].hand.push("ST2-10".into());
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
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-BLV5", "ST2-10"]); // stacked on top
        assert_eq!(c.players[0].hand.len(), 0); // moved out of hand
    }
}
