//! BT9-063 LoaderLeomon（ローダーレオモン） — Black Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Machine], Vaccine.
//! Digivolve: Black Lv.4: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Ultimate — no printed / inherited / security effect. Only its stat line and the single
//! digivolve requirement (a Black Lv.4 source, cost 2).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-063",
    name: "ローダーレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    ..CardDef::EMPTY
};
