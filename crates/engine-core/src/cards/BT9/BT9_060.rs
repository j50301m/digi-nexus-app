//! BT9-060 Grizzlymon（グリズモン） — Black Digimon, Lv.4, DP 5000, play cost 5, Champion, [Beast], Vaccine.
//! Digivolve: Black Lv.3: Cost 1.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Champion — no printed / inherited / security effect. Only its stat line and the single
//! digivolve requirement (a Black Lv.3 source, cost 1).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-060",
    name: "グリズモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 1,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    ..CardDef::EMPTY
};
