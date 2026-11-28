//! [Uka no Mitama]（宇迦之御魂） Token — created by EX8-037 Sakuyamon (X Antibody):
//!   "… play 1 [Uka no Mitama] Token. (Digimon/Yellow/9000 DP/＜Rush＞)"
//! Digimon / Yellow / DP 9000 / ＜Rush＞. No effect boxes beyond the one printed keyword.
//!
//! W2 §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the field,
//! and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken` with registry
//! key "EX8-UkaNoMitamaToken" — the `number` field MUST equal the file-stem-derived number
//! (`EX8_UkaNoMitamaToken` → `EX8-UkaNoMitamaToken`) so the build.rs `card()` registry and the
//! `Registry::get` field lookup agree (the EX6-DiaboromonToken convention). It is NOT a deck-legal
//! card. ＜Rush＞ (§16-3, can attack the turn it is played) is an engine-fixed printed `Property` icon.
//! The token prints NO level (the card text lists only Digimon/Yellow/9000 DP/＜Rush＞), so
//! `level: None` — like the EX2 level-less tokens.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX8-UkaNoMitamaToken",
    name: "宇迦之御魂",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    dp: CardNumber::new(9000),
    properties: &[Property::Rush],
    token: true,
    ..CardDef::EMPTY
};
