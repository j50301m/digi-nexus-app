//! BT4-007 Otamamon（オタマモン） — Red Digimon, Lv.3, DP 5000, play cost 2, Rookie, [Amphibian], Data.
//! Digivolve: Red Lv.2: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie — stats + one digivolve line, no effects.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-007",
    name: "オタマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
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
    traits: &[crate::TypeTrait::AMPHIBIAN],
    ..CardDef::EMPTY
};
