//! BT4-010 Fugamon（フーガモン） — Red Digimon, Lv.4, DP 3000, play cost 3, Champion, [Demon], Virus.
//! Digivolve: Red Lv.3: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Champion — stats + one digivolve line, no effects.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-010",
    name: "フーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 1,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DEMON],
    ..CardDef::EMPTY
};
