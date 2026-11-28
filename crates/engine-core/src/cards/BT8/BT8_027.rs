//! BT8-027 Scorpiomon（アノマロカリモン） — Blue Digimon, Lv.5, DP 8000, play cost 7, Ultimate, [Ancient Crustacean],
//! Data.
//! Digivolve: Blue Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — stats + the single Blue-Lv.4 digivolve line only (no boxes).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-027",
    name: "アノマロカリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::ANCIENT_CRUSTACEAN],
    ..CardDef::EMPTY
};
