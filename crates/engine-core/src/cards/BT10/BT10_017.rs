//! BT10-017 Bulucomon（ブルコモン） — Blue Digimon, Lv.3, DP 5000, play cost 2, Rookie, [Mini Dragon], Data.
//! Digivolve: Blue Lv.2: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie — no printed/inherited/security effects. Body is stats + the one digivolve line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-017",
    name: "ブルコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINI_DRAGON],
    ..CardDef::EMPTY
};
