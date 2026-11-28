//! BT8-076 Fangmon（ファングモン） — Purple Digimon, Lv.4, DP 4000, play cost 5, Champion, [Dark Animal], Data.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon
//!         it was battling.)
//! Inherited: (none)
//! Security: (none)
//!
//! The ＜Retaliation＞ here is a PRINTED (effect-box) keyword on the active Digimon — a top-card
//! `properties` icon (engine-fixed §16-13), not an inherited grant. No run logic.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-076",
    name: "ファングモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    properties: &[Property::Retaliation],
    ..CardDef::EMPTY
};
