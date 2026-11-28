//! BT1-032 Frigimon（ユキダルモン） — Blue Lv.4 Digimon, DP 4000, play cost 4, Champion, [Ice-Snow], Vaccine.
//! Digivolve: cost 2 from a Lv.3 Blue.
//! Effect: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: (none)
//! Security: (none)
//!
//! Printed ＜Jamming＞ (§16-7) — a keyword icon on the TOP card, so it is a `Property`, not an
//! `Effect`. The engine reads it via `has_keyword`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-032",
    name: "ユキダルモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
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
    traits: &[crate::TypeTrait::ICE_SNOW],
    properties: &[Property::Jamming],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_jamming() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["BT1-032"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }
}
