//! BT5-077 Vajramon（ヴァジラモン） — Purple Digimon, Lv.5, DP 8000, play cost 7, Ultimate, [Holy Beast]
//! [Deva], Vaccine.
//! Digivolve: Purple Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Pure vanilla Lv.5 Digimon — stats only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-077",
    name: "ヴァジラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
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
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
    ..CardDef::EMPTY
};
