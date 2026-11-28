//! BT4-065 Gotsumon（ゴツモン） — Black Digimon, Lv.3, DP 6000, play cost 4, Rookie, [Rock], Data.
//! Digivolve: cost 1 from a Lv.2 Black.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — a stats-only Digimon (no printed / inherited / security boxes).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-065",
    name: "ゴツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(4),
    form: Form::Rookie,
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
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
    traits: &[crate::TypeTrait::ROCK],
    ..CardDef::EMPTY
};
