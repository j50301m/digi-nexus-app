//! ST12-07 SkullMeramon（デスメラモン） — Red Digimon, Lv.5, DP 9000, play cost 6, Ultimate, [Flame], Data.
//! Digivolve: 3 from a Lv.4 Red.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — stats only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST12-07",
    name: "デスメラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::FLAME],
    ..CardDef::EMPTY
};
