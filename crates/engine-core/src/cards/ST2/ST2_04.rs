//! ST2-04 Bearmon（ベアモン） — Blue Digimon, Lv.3, DP 4000, play cost 3, [Beast].
//! Digivolve: cost 0 from Lv.2 Blue.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST2-04",
    name: "ベアモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::BEAST],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    static BLUE_EGG: CardDef = CardDef {
        number: "T-BEGG",
        name: "Blueeggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    #[test]
    fn digivolves_from_blue_lv2_for_cost_zero() {
        // §8-1: digivolve ST2-04 (Lv.3, cost 0, Blue) from a Blue Lv.2 base. Cost 0 means
        // memory does not shift. The card stacks on top and leaves hand.
        let reg = Registry::new(vec![&CARD, &BLUE_EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-BEGG"));
        g.players[0].hand.push("ST2-04".into());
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
        assert_eq!(c.memory, 0); // cost 0: no memory shift
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-BEGG", "ST2-04"]); // stacked on top
        assert_eq!(c.players[0].hand.len(), 0); // moved out of hand
    }
}
