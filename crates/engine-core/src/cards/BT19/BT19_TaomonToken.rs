//! [Taomon]（タオモン） Token — Yellow Digimon Token, NO level, DP 6000. Created by BT19-091 Trinity Burst!
//! ("Play 1 [Taomon] Token (Digimon/yellow/6000 DP)").
//! Effect: (none) — a plain stat token.
//!
//! §4-21: `token: true`, so it leaves the GAME (not the trash) when it leaves the field, and can't be
//! a deck/digivolution/link card. Created by `Op::CreateToken` (registry key "BT19-TaomonToken").
//! No printed level (Q3162). The NAME is "Taomon" so BT19-091's "can't play Tokens with the same names
//! as your Digimon" gate matches a controlled [Taomon] (incl. the Lv.5 Taomon ACE — §2-3-1-4 ACE is
//! not part of the name; Q3161).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT19-TaomonToken",
    name: "タオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    dp: CardNumber::new(6000),
    token: true,
    ..CardDef::EMPTY
};
