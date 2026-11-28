//! BT10-022 Brachiomon（ブラキモン） — Blue/Black Digimon, Lv.5, DP 9000, play cost 6, Ultimate, Data, [Plesiosaur].
//! Digivolve: Blue/Black Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla 2-colour Ultimate — no effects. The "Blue/Black Lv.4" printed cost line is TWO
//! single-colour OR `DigivolveReq` lines (a Lv.4 of EITHER colour digivolves for cost 3), never one
//! `colors:&[Blue,Black]` AND line.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-022",
    name: "ブラキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PLESIOSAUR],
    ..CardDef::EMPTY
};
