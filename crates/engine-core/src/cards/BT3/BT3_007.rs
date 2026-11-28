//! BT3-007 Agumon（アグモン） — Red Digimon, Lv.3, DP 4000, play cost 2, Rookie, [Reptile], Virus.
//! Digivolve: Red Lv.2: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie — no printed/inherited/security boxes; just stats + one digivolve line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-007",
    name: "アグモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::REPTILE],
    ..CardDef::EMPTY
};
