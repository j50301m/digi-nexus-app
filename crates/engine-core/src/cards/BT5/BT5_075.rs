//! BT5-075 Musyamon（ムシャモン） — Purple Digimon, Lv.4, DP 4000, play cost 4, Champion, [Wizard], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: (none)
//! Security: (none)
//!
//! Pure vanilla keyword — `Property::Jamming` (engine-fixed §16-9). No run logic.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-075",
    name: "ムシャモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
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
    traits: &[crate::TypeTrait::WIZARD],
    properties: &[Property::Jamming],
    ..CardDef::EMPTY
};
