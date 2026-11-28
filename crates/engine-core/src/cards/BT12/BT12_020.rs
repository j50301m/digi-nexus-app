//! BT12-020 Swimmon（スイムモン） — Blue Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Tropical Fish], Vaccine.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Lv.3 — stats only, no effects.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT12-020",
    name: "スイムモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::TROPICAL_FISH],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The card is registered with its printed stats and no effects.
    #[test]
    fn vanilla_stats() {
        assert_eq!(CARD.number, "BT12-020");
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 4000);
        assert!(CARD.effects.is_empty(), "vanilla — no effects");
        assert_eq!(CARD.digivolve.len(), 1);
    }
}
