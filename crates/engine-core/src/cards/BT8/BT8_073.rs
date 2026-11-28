//! BT8-073 Mushroomon（マッシュモン） — Purple Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Vegetation], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Pure vanilla — stats + digivolve line only, no run logic.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-073",
    name: "マッシュモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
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
    traits: &[crate::TypeTrait::VEGETATION],
    ..CardDef::EMPTY
};
