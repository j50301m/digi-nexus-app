//! BT11-053 Digitamamon（デジタマモン） — Green Digimon, Lv.5, DP 10000, play cost 7, Ultimate, [Perfect], Data.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Ultimate — stats only, no effect boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT11-053",
    name: "デジタマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PERFECT],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_stats() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 10000);
        assert_eq!(CARD.play_cost, 7);
        assert!(CARD.effects.is_empty(), "vanilla — no effects");
        assert!(CARD.persistent.is_empty(), "vanilla — no persistent");
        assert_eq!(CARD.digivolve.len(), 1);
    }
}
