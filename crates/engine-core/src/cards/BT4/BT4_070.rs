//! BT4-070 Meteormon（インセキモン） — Black Digimon, Lv.5, DP 8000, play cost 7, Ultimate, [Rock], Data.
//! Digivolve: cost 3 from a Lv.4 Black.
//! Effect: ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//! Inherited: (none)
//! Security: (none)
//!
//! ＜Reboot＞: the printed §16-11 keyword icon → `Property::Reboot` (engine-fixed: this Digimon
//! unsuspends during the opponent's unsuspend phase). No triggered effect.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-070",
    name: "インセキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::ROCK],
    properties: &[Property::Reboot],
    ..CardDef::EMPTY
};
