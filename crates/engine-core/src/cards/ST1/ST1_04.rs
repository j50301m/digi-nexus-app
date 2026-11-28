//! ST1-04 Dracomon（ドラコモン） — Red Digimon, Lv.3, DP 4000, play cost 3, [Dragon].
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! French-vanilla: stats only, no effect logic.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST1-04",
    name: "ドラコモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Rookie,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DRAGON],
    ..CardDef::EMPTY
};
