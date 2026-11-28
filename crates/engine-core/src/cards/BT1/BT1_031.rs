//! BT1-031 Monmon（コエモン） — Blue Lv.3 Digimon, DP 1000, play cost 4, Rookie, [Beast], Virus.
//! Digivolve: cost 1 from a Lv.2 Blue.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to
//!         force the opponent to attack it instead.)
//! Inherited: (none)
//! Security: (none)
//!
//! Printed ＜Blocker＞ (§16-5) — a keyword icon on the TOP card, so it is a `Property`, not an
//! `Effect`. The engine reads it via `has_keyword`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-031",
    name: "コエモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::BEAST],
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["BT1-031"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
