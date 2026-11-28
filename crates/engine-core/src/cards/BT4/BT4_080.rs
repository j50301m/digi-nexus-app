//! BT4-080 Bakemon（バケモン） — Purple Digimon, Lv.4, DP 6000, play cost 5, Champion, [Ghost], Virus.
//! Digivolve: cost 2 from a Lv.3 Purple.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — a stats-only Digimon (no printed / inherited / security boxes).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-080",
    name: "バケモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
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
    traits: &[crate::TypeTrait::GHOST],
    ..CardDef::EMPTY
};
