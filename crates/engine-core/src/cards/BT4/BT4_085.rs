//! BT4-085 Phantomon（ファントモン） — Purple Digimon, Lv.5, DP 10000, play cost 7, Ultimate, [Ghost], Virus.
//! Digivolve: cost 3 from a Lv.4 Purple.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Ultimate — stats + digivolve line only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-085",
    name: "ファントモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::GHOST],
    ..CardDef::EMPTY
};
