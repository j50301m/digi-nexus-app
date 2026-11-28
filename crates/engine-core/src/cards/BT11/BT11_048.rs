//! BT11-048 ModokiBetamon（モドキベタモン） — Green Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Amphibian], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie — stats only, no effect boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT11-048",
    name: "モドキベタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AMPHIBIAN],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_stats() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 4000);
        assert_eq!(CARD.play_cost, 3);
        assert!(CARD.effects.is_empty(), "vanilla — no effects");
        assert!(CARD.persistent.is_empty(), "vanilla — no persistent");
        assert_eq!(CARD.digivolve.len(), 1);
    }
}
