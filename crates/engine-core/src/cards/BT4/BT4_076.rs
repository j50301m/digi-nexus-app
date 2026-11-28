//! BT4-076 Gabumon（ガブモン） — Purple Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Reptile], Virus.
//! Digivolve: cost 0 from a Lv.2 Purple.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — a stats-only Digimon (no printed / inherited / security boxes).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-076",
    name: "ガブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::REPTILE],
    ..CardDef::EMPTY
};
