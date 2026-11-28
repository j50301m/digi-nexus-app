//! [Volée & Zerdrücken]（ヴォーレ＆ツェードルゥケン） Token — created by EX7-058 LadyDevimon (X Antibody):
//!   "… you may play 1 [Volée & Zerdrücken] Token. (Digimon/Lv. 4/Purple/5000 DP/＜Blocker＞＜Retaliation＞)"
//! Digimon / Purple / Lv.4 / DP 5000 / ＜Blocker＞ ＜Retaliation＞. No effect boxes beyond the two
//! printed keywords.
//!
//! W2 §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the field,
//! and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken` (registry key
//! "EX7-VoleeZerdrucken"); it is NOT a deck-legal card. ＜Blocker＞ (§16-1) + ＜Retaliation＞ (§16-13)
//! are engine-fixed printed `Property` icons.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX7-VoleeZerdrucken",
    name: "ヴォーレ＆ツェードルゥケン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    properties: &[Property::Blocker, Property::Retaliation],
    token: true,
    ..CardDef::EMPTY
};
