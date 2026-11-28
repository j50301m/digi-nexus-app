//! ST12-02 Candlemon（キャンドモン） — Red Digimon, Lv.3, DP 3000, play cost 2, Rookie, [Flame], Data.
//! Digivolve: 0 from a Lv.2 Red.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla — stats only.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST12-02",
    name: "キャンドモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::FLAME],
    ..CardDef::EMPTY
};
