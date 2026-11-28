//! BT5-080 Zanbamon（ザンバモン） — Purple Digimon, Lv.6, DP 10000, play cost 10, Mega, [Wizard], Virus.
//! Digivolve: Purple Lv.5: Cost 2.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the
//!         Digimon it was battling.)
//! Inherited: (none)
//! Security: (none)
//!
//! Pure vanilla keyword — `Property::Retaliation` (engine-fixed §16-13). No run logic.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-080",
    name: "ザンバモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::WIZARD],
    properties: &[Property::Retaliation],
    ..CardDef::EMPTY
};
