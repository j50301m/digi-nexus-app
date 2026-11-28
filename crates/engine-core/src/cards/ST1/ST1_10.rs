//! ST1-10 Phoenixmon（ホウオウモン） — Red Digimon, Lv.6, DP 12000, play cost 10, [Holy Beast].
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! French-vanilla: stats only, no effect logic.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST1-10",
    name: "ホウオウモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
    ..CardDef::EMPTY
};
