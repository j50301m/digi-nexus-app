//! BT8-034 Elecmon（エレキモン） — Yellow Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Mammal], Data.
//! Digivolve: Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Lv.3 — stats + the printed Lv.2 cost-0 digivolve line only, no effect boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-034",
    name: "エレキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow], // oracle: "Yellow 0 from Lv.2"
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
