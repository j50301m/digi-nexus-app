//! ST12-05 Meramon（メラモン） — Red Digimon, Lv.4, DP 4000, play cost 4, Champion, [Flame], Data.
//! Digivolve: 1 from a Lv.3 Red.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — stats only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST12-05",
    name: "メラモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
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
    traits: &[crate::TypeTrait::FLAME],
    ..CardDef::EMPTY
};
