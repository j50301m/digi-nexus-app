//! ST1-05 Birdramon（バードラモン） — Red Digimon, Lv.4, DP 5000, play cost 4, [Giant Bird].
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! French-vanilla: stats only, no effect logic.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST1-05",
    name: "バードラモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::GIANT_BIRD],
    ..CardDef::EMPTY
};
