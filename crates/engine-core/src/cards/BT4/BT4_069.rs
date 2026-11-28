//! BT4-069 Blimpmon（ブリンプモン） — Black Digimon, Lv.4, DP 7000, play cost 6, Champion, [Machine], Data.
//! Digivolve: cost 2 from a Lv.3 Black.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — a stats-only Digimon (no printed / inherited / security boxes).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-069",
    name: "ブリンプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    form: Form::Champion,
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::MACHINE],
    ..CardDef::EMPTY
};
