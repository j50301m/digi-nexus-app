//! BT5-073 Pillomon（ピロモン） — Purple Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Mammal], Vaccine.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Pure vanilla Rookie — stats only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-073",
    name: "ピロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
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
    traits: &[crate::TypeTrait::MAMMAL],
    ..CardDef::EMPTY
};
