//! BT9-010 Atamadekachimon（アタマデカチモン） — Red Digimon, Lv.4, DP 7000, play cost 5, Champion, [Dinosaur], Data.
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A fully-vanilla Champion — stats + one digivolve line, no effects.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-010",
    name: "アタマデカチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    ..CardDef::EMPTY
};
