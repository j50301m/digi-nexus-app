//! BT8-078 Karatenmon（カラテンモン） — Purple Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Wizard], Virus.
//! Digivolve: Purple Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Pure vanilla — stats + digivolve line only, no run logic.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-078",
    name: "カラテンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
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
    traits: &[crate::TypeTrait::WIZARD],
    ..CardDef::EMPTY
};
