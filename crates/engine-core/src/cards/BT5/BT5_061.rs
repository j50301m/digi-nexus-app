//! BT5-061 Commandramon（コマンドラモン） — Black Digimon, Lv.3, DP 2000, play cost 4, Rookie, [Cyborg]
//! [D-Brigade], Virus.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to
//!         force the opponent to attack it instead.)
//! Inherited: (none)
//! Security: (none)
//!
//! Pure vanilla ＜Blocker＞ — `Property::Blocker` (engine-fixed §16-5). No run logic.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-061",
    name: "コマンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::D_BRIGADE],
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};
