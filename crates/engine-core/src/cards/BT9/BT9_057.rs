//! BT9-057 Bearmon（ベアモン） — Black Digimon, Lv.3, DP 3000, play cost 2, Rookie, [Beast], Vaccine.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Rookie — no printed / inherited / security effect. Only its stat line and the single
//! digivolve requirement (a Black Lv.2 source, cost 0).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-057",
    name: "ベアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    ..CardDef::EMPTY
};
