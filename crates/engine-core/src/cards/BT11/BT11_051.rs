//! BT11-051 Ogremon（オーガモン） — Green Digimon, Lv.4, DP 7000, play cost 5, Champion, [Demon], Virus.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Champion — stats only, no effect boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT11-051",
    name: "オーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DEMON],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_stats() {
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.dp, 7000);
        assert_eq!(CARD.play_cost, 5);
        assert!(CARD.effects.is_empty(), "vanilla — no effects");
        assert!(CARD.persistent.is_empty(), "vanilla — no persistent");
        assert_eq!(CARD.digivolve.len(), 1);
    }
}
