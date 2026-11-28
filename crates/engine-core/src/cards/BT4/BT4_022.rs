//! BT4-022 Sangomon（サンゴモン） — Blue Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Mollusk], Data, rarity C.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Lv.3 — stats + one digivolve line, no effects.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-022",
    name: "サンゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::MOLLUSK],
    ..CardDef::EMPTY
};
