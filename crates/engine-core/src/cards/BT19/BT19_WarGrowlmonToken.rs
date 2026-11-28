//! [WarGrowlmon]（メガログラウモン） Token — Red Digimon Token, NO level, DP 6000. Created by BT19-091 Trinity Burst!
//! ("Play 1 [WarGrowlmon] Token (Digimon/red/6000 DP)").
//! Effect: (none) — a plain stat token.
//!
//! §4-21: `token: true`, so it leaves the GAME (not the trash) when it leaves the field, and can't be
//! a deck/digivolution/link card. Created by `Op::CreateToken` (registry key "BT19-WarGrowlmonToken").
//! The token has NO printed level (Q3162: the tokens have no level → they can't be the "level 5
//! Digimon" Trinity Burst's `then` clause chooses). The NAME is "WarGrowlmon" so BT19-091's "can't play
//! Tokens with the same names as your Digimon" gate matches a controlled [WarGrowlmon] (incl. the Lv.5
//! WarGrowlmon ACE, whose name is "WarGrowlmon" — §2-3-1-4 ACE is not part of the name; Q3161).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT19-WarGrowlmonToken",
    name: "メガログラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    dp: CardNumber::new(6000),
    token: true,
    ..CardDef::EMPTY
};
